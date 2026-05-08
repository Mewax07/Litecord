use std::sync::Arc;

use gpui::{AnyElement, Hsla, Image, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use litecord_comp::{Avatar, Sizable, StyledExt, h_flex, v_flex};

#[derive(Clone, Copy)]
pub struct MessageColors {
    pub muted_foreground: Hsla,
    pub muted_hover: Hsla,
}

#[derive(Clone)]
pub struct ChatMessage {
    pub id: Option<String>,
    pub sender: SharedString,
    pub sender_initial: SharedString,
    pub sender_avatar: Option<Arc<Image>>,
    pub content: SharedString,
    pub timestamp: SharedString,
    pub timestamp_secs: u64,
}

impl ChatMessage {
    pub fn is_continuation_of(&self, prev: &ChatMessage) -> bool {
        self.sender == prev.sender && self.timestamp_secs.saturating_sub(prev.timestamp_secs) < 300
    }
}

pub fn snowflake_to_secs(id: &str) -> u64 {
    const DISCORD_EPOCH_MS: u64 = 1_420_070_400_000;
    id.parse::<u64>()
        .map(|n| ((n >> 22) + DISCORD_EPOCH_MS) / 1000)
        .unwrap_or(0)
}

pub fn format_snowflake(id: &str) -> (SharedString, u64) {
    let secs = snowflake_to_secs(id);
    (format_secs(secs), secs)
}

pub fn format_now() -> (SharedString, u64) {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    (format_secs(secs), secs)
}

fn format_secs(secs: u64) -> SharedString {
    let hour = (secs / 3600) % 24;
    let minute = (secs / 60) % 60;
    SharedString::from(format!("Today at {:02}:{:02}", hour, minute))
}

pub fn unix_day(secs: u64) -> u64 {
    secs / 86400
}

pub fn day_label(secs: u64) -> SharedString {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let today = now_secs / 86400;
    let msg_day = secs / 86400;

    if msg_day == today {
        return SharedString::from("Today");
    }
    if msg_day == today.saturating_sub(1) {
        return SharedString::from("Yesterday");
    }

    let (y, m, d) = days_to_ymd(msg_day);
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ][(m as usize).saturating_sub(1).min(11)];
    SharedString::from(format!("{d} {month} {y}"))
}

fn days_to_ymd(days: u64) -> (u64, u64, u64) {
    let z = days as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as u64, m, d)
}

const AVATAR_PX: f32 = 48.;

pub fn render_message(msg: &ChatMessage, ix: usize, is_continuation: bool, colors: MessageColors) -> AnyElement {
    let content = msg.content.clone();

    if is_continuation {
        h_flex()
            .id(ix)
            .w_full()
            .px_1()
            .py_0p5()
            .rounded_md()
            .hover(move |this| this.bg(colors.muted_hover))
            .child(div().w(px(AVATAR_PX)).flex_shrink_0())
            .child(div().flex_1().min_w_0().text_sm().child(content))
            .into_any_element()
    } else {
        let sender = msg.sender.clone();
        let timestamp = msg.timestamp.clone();
        let initial = msg.sender_initial.clone();
        let avatar = msg.sender_avatar.clone();

        h_flex()
            .id(ix)
            .items_start()
            .gap_3()
            .w_full()
            .px_4()
            .py_1()
            .rounded_md()
            .hover(move |this| this.bg(colors.muted_hover))
            .child(match avatar {
                Some(img) => Avatar::new().src(img).small().into_any_element(),
                None => Avatar::new().name(initial).small().into_any_element(),
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_baseline()
                            .child(div().font_bold().text_sm().child(sender))
                            .child(div().text_xs().text_color(colors.muted_foreground).child(timestamp)),
                    )
                    .child(div().text_sm().child(content)),
            )
            .into_any_element()
    }
}
