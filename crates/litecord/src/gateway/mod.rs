mod types;
use types::*;
pub use types::{FriendPresence, GatewayEvent, GatewayMessage, UserStatus};

use flate2::{Decompress, FlushDecompress, Status};
use std::{
    fs, io,
    net::TcpStream,
    sync::mpsc::{self, Sender},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tungstenite::{Message, WebSocket, connect, stream::MaybeTlsStream};

const DUMP_LOGS: bool = true;

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn dump_event(text: &str) {
    if !DUMP_LOGS {
        return;
    }
    let ts = now_ms();
    let op = serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|v| v.get("op").and_then(|o| o.as_u64()))
        .unwrap_or(99);
    let t = serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|v| v.get("t").and_then(|t| t.as_str()).map(str::to_owned))
        .unwrap_or_else(|| "none".into());

    let _ = fs::create_dir_all("debug");
    let path = format!("debug/gateway_op{}_{t}_{ts}.json", op);

    let content = serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|v| serde_json::to_string_pretty(&v).ok())
        .unwrap_or_else(|| text.to_owned());
    if let Err(e) = fs::write(&path, content) {
        eprintln!("[gateway] dump_event write error: {e}");
    }
}

fn dump_parse_error(text: &str, error: &serde_json::Error) {
    if !DUMP_LOGS {
        return;
    }
    let ts = now_ms();
    let _ = fs::create_dir_all("debug");
    let path = format!("debug/gateway_parse_error_{ts}.txt");
    let content = format!(
        "Error: {error}\nLine: {}\nColumn: {}\n\nRaw payload:\n{text}",
        error.line(),
        error.column()
    );
    if let Err(e) = fs::write(&path, content) {
        eprintln!("[gateway] dump_parse_error write error: {e}");
    }
}

use crate::api::{CHROME_VERSION, CLIENT_BUILD_NUMBER, build_ua};

enum FeedResult {
    Incomplete,
    Ready(String),
    Corrupted,
}

struct ZlibCtx {
    decompress: Decompress,
    buf: Vec<u8>,
}

impl ZlibCtx {
    fn new() -> Self {
        Self {
            decompress: Decompress::new(true),
            buf: Vec::new(),
        }
    }

    fn feed(&mut self, data: &[u8]) -> FeedResult {
        self.buf.extend_from_slice(data);
        if !self.buf.ends_with(&[0x00, 0x00, 0xff, 0xff]) {
            return FeedResult::Incomplete;
        }
        let input = std::mem::take(&mut self.buf);
        let mut out = Vec::with_capacity((input.len() * 8).max(131072));
        let base_in = self.decompress.total_in();

        loop {
            let consumed = (self.decompress.total_in() - base_in) as usize;
            if consumed >= input.len() {
                break;
            }
            let remaining = &input[consumed..];

            if out.capacity().saturating_sub(out.len()) < 65536 {
                out.reserve(65536);
            }

            let prev_in = self.decompress.total_in();
            let prev_out = self.decompress.total_out();

            match self
                .decompress
                .decompress_vec(remaining, &mut out, FlushDecompress::None)
            {
                Ok(Status::StreamEnd) => break,
                Ok(Status::Ok) | Ok(Status::BufError) => {}
                Err(e) => {
                    eprintln!("[gateway] zlib decompress error: {e}");
                    return FeedResult::Corrupted;
                }
            }

            let new_in = self.decompress.total_in();
            let new_out = self.decompress.total_out();

            if new_in == prev_in && new_out == prev_out {
                eprintln!(
                    "[gateway] zlib: deadlock at byte {consumed}/{} — stream corrupted",
                    input.len()
                );
                return FeedResult::Corrupted;
            }
        }

        if out.is_empty() {
            eprintln!(
                "[gateway] zlib: empty output — first bytes: {:02x?}",
                &input[..input.len().min(16)]
            );
            return FeedResult::Corrupted;
        }

        match String::from_utf8(out) {
            Ok(s) => FeedResult::Ready(s),
            Err(_) => {
                eprintln!("[gateway] zlib: output is not valid UTF-8");
                FeedResult::Corrupted
            }
        }
    }
}

pub fn start(token: String) -> mpsc::Receiver<GatewayEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        eprintln!("[gateway] thread started");
        match run(token, tx.clone()) {
            Ok(()) => eprintln!("[gateway] thread exited cleanly"),
            Err(e) => {
                eprintln!("[gateway] thread error: {e}");
                let _ = tx.send(GatewayEvent::Error(e.to_string()));
            }
        }
    });
    rx
}

fn configure_timeout(socket: &mut WebSocket<MaybeTlsStream<TcpStream>>) -> io::Result<()> {
    let timeout = Some(Duration::from_millis(100));
    #[allow(unreachable_patterns)]
    match socket.get_mut() {
        MaybeTlsStream::Plain(s) => s.set_read_timeout(timeout),
        MaybeTlsStream::Rustls(s) => s.get_ref().set_read_timeout(timeout),
        _ => Ok(()),
    }
}

fn run(token: String, tx: Sender<GatewayEvent>) -> anyhow::Result<()> {
    use tungstenite::client::IntoClientRequest;

    eprintln!("[gateway] connecting to {GATEWAY_URL}");

    let mut request = GATEWAY_URL.into_client_request()?;
    {
        let headers = request.headers_mut();
        headers.insert("User-Agent", build_ua().parse()?);
        headers.insert("Origin", "https://discord.com".parse()?);
    }

    let (mut socket, response) = connect(request)?;
    eprintln!("[gateway] WebSocket connected (HTTP {})", response.status());
    configure_timeout(&mut socket)?;

    let mut zlib = ZlibCtx::new();
    let mut sequence: Option<u64> = None;
    let mut heartbeat_interval = Duration::from_millis(41250);
    let mut last_heartbeat = Instant::now();
    let mut heartbeat_acked = true;
    let mut identified = false;

    loop {
        if identified && last_heartbeat.elapsed() >= heartbeat_interval {
            if !heartbeat_acked {
                eprintln!("[gateway] heartbeat not acked — zombied connection, reconnecting");
                let _ = tx.send(GatewayEvent::Reconnect);
                break;
            }
            eprintln!("[gateway] sending heartbeat (seq={sequence:?})");
            let hb = serde_json::json!({ "op": 1, "d": sequence });
            socket.send(Message::Text(hb.to_string().into()))?;
            last_heartbeat = Instant::now();
            heartbeat_acked = false;
        }

        match socket.read() {
            Ok(Message::Binary(data)) => {
                eprintln!("[gateway] binary frame ({} bytes)", data.len());
                match zlib.feed(&data) {
                    FeedResult::Ready(text) => {
                        eprintln!("[gateway] decompressed: {}…", &text[..text.len().min(120)]);
                        dump_event(&text);
                        process_message(
                            &text,
                            &tx,
                            &mut socket,
                            &mut sequence,
                            &mut heartbeat_interval,
                            &mut last_heartbeat,
                            &mut heartbeat_acked,
                            &mut identified,
                            &token,
                        )?;
                    }
                    FeedResult::Incomplete => {
                        eprintln!("[gateway] binary frame buffered (no flush suffix yet)");
                    }
                    FeedResult::Corrupted => {
                        eprintln!("[gateway] zlib stream corrupted — reconnecting");
                        let _ = tx.send(GatewayEvent::Reconnect);
                        break;
                    }
                }
            }
            Ok(Message::Text(text)) => {
                eprintln!("[gateway] text frame: {}…", &text[..text.len().min(120)]);
                dump_event(&text);
                process_message(
                    &text,
                    &tx,
                    &mut socket,
                    &mut sequence,
                    &mut heartbeat_interval,
                    &mut last_heartbeat,
                    &mut heartbeat_acked,
                    &mut identified,
                    &token,
                )?;
            }
            Ok(Message::Ping(data)) => {
                eprintln!("[gateway] ping received, sending pong");
                socket.send(Message::Pong(data))?;
            }
            Ok(Message::Close(frame)) => {
                eprintln!("[gateway] close frame received: {frame:?}");
                break;
            }
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => {}
            Err(e) => {
                eprintln!("[gateway] read error: {e}");
                return Err(e.into());
            }
        }
    }

    eprintln!("[gateway] run() loop exited");
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn process_message<S: io::Read + io::Write>(
    text: &str,
    tx: &Sender<GatewayEvent>,
    socket: &mut WebSocket<S>,
    sequence: &mut Option<u64>,
    heartbeat_interval: &mut Duration,
    last_heartbeat: &mut Instant,
    heartbeat_acked: &mut bool,
    identified: &mut bool,
    token: &str,
) -> anyhow::Result<()> {
    let payload: GatewayPayload = match serde_json::from_str(text) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[gateway] payload parse error: {e}");
            dump_parse_error(text, &e);
            return Ok(());
        }
    };

    if let Some(s) = payload.s {
        *sequence = Some(s);
    }

    eprintln!("[gateway] op={} t={:?} s={:?}", payload.op, payload.t, payload.s);

    match payload.op {
        10 => {
            if let Some(interval) = payload
                .d
                .as_ref()
                .and_then(|d| d.get("heartbeat_interval"))
                .and_then(|v| v.as_u64())
            {
                *heartbeat_interval = Duration::from_millis(interval);
                eprintln!("[gateway] Hello — heartbeat_interval={interval}ms");
            }
            *last_heartbeat = Instant::now();
            *heartbeat_acked = true;

            eprintln!("[gateway] sending IDENTIFY");
            let identify = IdentifyPayload {
                op: 2,
                d: IdentifyData {
                    token: token.to_string(),
                    capabilities: 16381,
                    compress: false,
                    client_state: ClientState {
                        guild_versions: serde_json::Map::new(),
                    },
                    presence: InitialPresence {
                        status: "unknown".into(),
                        since: 0,
                        activities: vec![],
                        afk: false,
                    },
                    properties: ClientProperties {
                        os: "Windows".into(),
                        browser: "Discord Client".into(),
                        device: "discord_desktop".into(),
                        system_locale: "en-US".into(),
                        browser_user_agent: build_ua(),
                        browser_version: CHROME_VERSION.into(),
                        os_version: "10".into(),
                        referrer: String::new(),
                        referring_domain: String::new(),
                        referrer_current: String::new(),
                        referring_domain_current: String::new(),
                        release_channel: "stable".into(),
                        client_build_number: CLIENT_BUILD_NUMBER,
                        client_event_source: None,
                    },
                },
            };
            socket.send(Message::Text(serde_json::to_string(&identify)?.into()))?;
            *identified = true;
            eprintln!("[gateway] IDENTIFY sent");
        }
        11 => {
            eprintln!("[gateway] heartbeat ACK received");
            *heartbeat_acked = true;
        }
        1 => {
            eprintln!("[gateway] server requested heartbeat");
            let hb = serde_json::json!({ "op": 1, "d": *sequence });
            socket.send(Message::Text(hb.to_string().into()))?;
        }
        7 => {
            eprintln!("[gateway] reconnect requested by server");
            let _ = tx.send(GatewayEvent::Reconnect);
        }
        9 => {
            let resumable = payload.d.as_ref().and_then(|d| d.as_bool()).unwrap_or(false);
            eprintln!("[gateway] invalid session (resumable={resumable})");
            let _ = tx.send(GatewayEvent::InvalidSession(resumable));
        }
        0 => {
            eprintln!("[gateway] dispatch event: {:?}", payload.t);
            dispatch(payload.t.as_deref().unwrap_or(""), payload.d, tx);
        }
        _ => {
            eprintln!("[gateway] unknown op {}", payload.op);
        }
    }

    Ok(())
}

fn dispatch(event: &str, data: Option<serde_json::Value>, tx: &Sender<GatewayEvent>) {
    let d = match data {
        Some(d) => d,
        None => return,
    };

    match event {
        "READY" => {
            let session_id = d.get("session_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let username = d
                .get("user")
                .and_then(|u| u.get("username"))
                .and_then(|v| v.as_str())
                .unwrap_or("?");
            eprintln!("[gateway] READY — user={username} session={session_id}");
            let _ = tx.send(GatewayEvent::Ready { session_id });
        }
        "READY_SUPPLEMENTAL" => {
            let presences: Vec<FriendPresence> = d
                .get("merged_presences")
                .and_then(|mp| mp.get("friends"))
                .and_then(|f| f.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|entry| {
                            let user_id = entry.get("user_id")?.as_str()?.to_string();
                            let status =
                                UserStatus::from_str(entry.get("status").and_then(|s| s.as_str()).unwrap_or("offline"));
                            let last_active_ms = entry
                                .get("processed_at_timestamp")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0);
                            Some(FriendPresence {
                                user_id,
                                status,
                                last_active_ms,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            eprintln!("[gateway] READY_SUPPLEMENTAL — {} friend presences", presences.len());
            let _ = tx.send(GatewayEvent::FriendPresences(presences));
        }
        "PRESENCE_UPDATE" => {
            if let Some(user_id) = d.get("user").and_then(|u| u.get("id")).and_then(|v| v.as_str()) {
                let status = UserStatus::from_str(d.get("status").and_then(|s| s.as_str()).unwrap_or("offline"));
                let last_active_ms = 0u64;
                eprintln!("[gateway] PRESENCE_UPDATE user={user_id} status={status:?}");
                let _ = tx.send(GatewayEvent::PresenceUpdate(FriendPresence {
                    user_id: user_id.to_string(),
                    status,
                    last_active_ms,
                }));
            }
        }
        "READY_SUPPLEMENTAL" => {}
        "MESSAGE_CREATE" => match serde_json::from_value::<GatewayMessage>(d.clone()) {
            Ok(msg) => {
                eprintln!(
                    "[gateway] MESSAGE_CREATE channel={} author={} content={:?}",
                    msg.channel_id,
                    msg.author.display_name(),
                    &msg.content[..msg.content.len().min(60)]
                );
                let _ = tx.send(GatewayEvent::MessageCreate(msg));
            }
            Err(e) => {
                eprintln!("[gateway] MESSAGE_CREATE parse error: {e}");
                if DUMP_LOGS {
                    let ts = now_ms();
                    let _ = fs::create_dir_all("debug");
                    let path = format!("debug/gateway_MESSAGE_CREATE_parse_error_{ts}.txt");
                    let content = format!(
                        "Error: {e}\n\nRaw d field:\n{}",
                        serde_json::to_string_pretty(&d).unwrap_or_default()
                    );
                    let _ = fs::write(path, content);
                }
            }
        },
        "MESSAGE_UPDATE" => {
            let id = d.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let channel_id = d.get("channel_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let content = d.get("content").and_then(|v| v.as_str()).map(|s| s.to_string());
            if !id.is_empty() {
                let _ = tx.send(GatewayEvent::MessageUpdate {
                    id,
                    channel_id,
                    content,
                });
            }
        }
        "MESSAGE_DELETE" => {
            let id = d.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let channel_id = d.get("channel_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if !id.is_empty() {
                let _ = tx.send(GatewayEvent::MessageDelete { id, channel_id });
            }
        }
        "TYPING_START" => {
            let channel_id = d.get("channel_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let user_id = d.get("user_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if !channel_id.is_empty() {
                let _ = tx.send(GatewayEvent::TypingStart { channel_id, user_id });
            }
        }
        other => {
            eprintln!("[gateway] unhandled dispatch event: {other}");
        }
    }
}
