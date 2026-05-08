use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, Image, InteractiveElement, IntoElement, ParentElement,
    Render, ScrollHandle, SharedString, Styled, Subscription, Task, Window, div, hsla, prelude::FluentBuilder, px,
};
use litecord_comp::{
    ActiveTheme, Avatar, IconName, Input, InputEvent, InputState, Sidebar, SidebarFooter, SidebarGroup, SidebarHeader,
    SidebarMenu, SidebarMenuItem, SidebarToggleButton, Sizable, StyledExt, body, h_flex, v_flex,
};

use crate::api::{
    CachedImage, ChannelGroups, DiscordDisplayNameStyle, DiscordUser, DmChannel, HISTORY_PAGE, SessionManager,
    fetch_image, get_dms, get_me, get_messages,
};
use crate::gateway::{self, GatewayEvent, UserStatus};

use super::chat::{
    ChatMessage, HistoryProps, MessageColors, build_chat_content, day_label, format_now, format_snowflake, unix_day,
};

struct ChannelState {
    oldest_id: Option<String>,
    has_more: bool,
    loading: bool,
    scroll_handle: ScrollHandle,
    /// Prevents scroll-to-top from re-triggering immediately after a load finishes.
    load_cooldown_until: Option<Instant>,
}

impl Default for ChannelState {
    fn default() -> Self {
        Self {
            oldest_id: None,
            has_more: true,
            loading: false,
            scroll_handle: ScrollHandle::new(),
            load_cooldown_until: None,
        }
    }
}

enum Screen {
    Home,
    Chat(DmChannel),
}

impl Screen {
    fn is_home(&self) -> bool {
        matches!(self, Screen::Home)
    }

    fn active_channel_id(&self) -> Option<&str> {
        match self {
            Screen::Chat(ch) => Some(&ch.id),
            _ => None,
        }
    }
}

pub struct MainView {
    collapsed: bool,

    dms: Vec<DmChannel>,
    images: HashMap<String, CachedImage>,

    _load_task: Option<Task<()>>,
    _dms_task: Option<Task<()>>,
    _gateway_task: Option<Task<()>>,

    discord_user: Option<DiscordUser>,
    session_manager: SessionManager,
    error: Option<String>,

    search_input: Option<Entity<InputState>>,
    search_query: String,
    _search_subscription: Option<Subscription>,

    current_screen: Screen,

    chat_input: Option<Entity<InputState>>,
    _chat_subscription: Option<Subscription>,
    chat_max_rows: usize,
    messages: HashMap<String, Vec<ChatMessage>>,
    pending_send: bool,

    presences: HashMap<String, UserStatus>,
    typing: HashMap<String, HashMap<String, Instant>>,
    channel_state: HashMap<String, ChannelState>,
}

impl MainView {
    pub fn new(session_manager: SessionManager, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            collapsed: false,
            dms: vec![],
            images: HashMap::new(),
            _load_task: None,
            _dms_task: None,
            _gateway_task: None,
            discord_user: None,
            session_manager,
            error: None,
            search_input: None,
            search_query: String::new(),
            _search_subscription: None,
            current_screen: Screen::Home,
            chat_input: None,
            _chat_subscription: None,
            chat_max_rows: 6,
            messages: HashMap::new(),
            pending_send: false,
            presences: HashMap::new(),
            typing: HashMap::new(),
            channel_state: HashMap::new(),
        };
        view.fetch_me(cx);
        view.channels_list(cx);
        view.start_gateway(cx);
        view
    }

    fn set_screen(&mut self, screen: Screen, cx: &mut Context<Self>) {
        if let Screen::Chat(ref ch) = screen {
            let channel_id = ch.id.clone();
            if !self.channel_state.contains_key(&channel_id) {
                self.channel_state.insert(channel_id.clone(), ChannelState::default());
                self.load_history(channel_id, cx);
            }
        }
        self.current_screen = screen;
        self.chat_input = None;
        self._chat_subscription = None;
        self.pending_send = false;
        cx.notify();
    }

    fn load_history(&mut self, channel_id: String, cx: &mut Context<Self>) {
        let state = self.channel_state.entry(channel_id.clone()).or_default();

        if state.loading || !state.has_more {
            return;
        }
        state.loading = true;

        let before_id = state.oldest_id.clone();
        let is_initial_load = before_id.is_none();
        let session = match self.session_manager.active() {
            Ok(s) => s.clone(),
            Err(_) => {
                if let Some(s) = self.channel_state.get_mut(&channel_id) {
                    s.loading = false;
                }
                return;
            }
        };

        cx.spawn(async move |handle, cx| {
            let channel_id_for_update = channel_id.clone();
            let result = cx
                .background_executor()
                .spawn(async move { get_messages(&session, &channel_id, HISTORY_PAGE, before_id.as_deref()) })
                .await;

            handle
                .update(cx, |view, cx| {
                    let channel_id = channel_id_for_update;
                    let state = view.channel_state.entry(channel_id.clone()).or_default();
                    state.loading = false;

                    match result {
                        Ok(mut api_msgs) => {
                            api_msgs.reverse();

                            state.has_more = api_msgs.len() == HISTORY_PAGE as usize;
                            if let Some(oldest) = api_msgs.first() {
                                state.oldest_id = Some(oldest.id.clone());
                            }
                            // Prevent immediate re-trigger when the user is still near the top.
                            state.load_cooldown_until = Some(Instant::now() + Duration::from_millis(1200));

                            let chat_msgs: Vec<ChatMessage> = api_msgs
                                .into_iter()
                                .map(|m| {
                                    let name = m.author.display_name().to_string();
                                    let initial = name.chars().next().unwrap_or('?').to_string();
                                    let (timestamp, timestamp_secs) = format_snowflake(&m.id);
                                    let content = m.display_content();
                                    ChatMessage {
                                        id: Some(m.id),
                                        sender: SharedString::from(name),
                                        sender_initial: SharedString::from(initial),
                                        sender_avatar: None,
                                        content: SharedString::from(content),
                                        timestamp,
                                        timestamp_secs,
                                    }
                                })
                                .collect();

                            let existing = view.messages.entry(channel_id.clone()).or_default();
                            let mut combined = chat_msgs;
                            combined.append(existing);
                            *existing = combined;

                            if is_initial_load {
                                if let Some(s) = view.channel_state.get(&channel_id) {
                                    s.scroll_handle.scroll_to_bottom();
                                }
                            }

                            cx.notify();
                        }
                        Err(e) => {
                            eprintln!("[history] load error: {e}");
                            cx.notify();
                        }
                    }
                })
                .ok();
        })
        .detach();
    }

    fn ensure_search_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_input.is_some() {
            return;
        }
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search...").multi_line(false));
        let sub = cx.observe(&input, |this, entity, cx| {
            this.search_query = entity.read(cx).value().to_string().to_lowercase();
            cx.notify();
        });
        self.search_input = Some(input);
        self._search_subscription = Some(sub);
    }

    fn ensure_chat_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.chat_input.is_some() {
            return;
        }
        let max_rows = self.chat_max_rows;

        let active_channel: Option<DmChannel> = match &self.current_screen {
            Screen::Chat(ch) => Some(ch.clone()),
            _ => None,
        };
        let name = active_channel
            .as_ref()
            .map(|ch| SharedString::from(ch.display_name()))
            .unwrap_or_else(|| SharedString::from("Litecord"));

        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(format!("Send a message to @{name}"))
                .auto_grow(1, max_rows)
        });
        let sub = cx.subscribe(&input, |this, _entity, event, cx| {
            if let InputEvent::PressEnter { secondary: true } = event {
                this.pending_send = true;
                cx.notify();
            }
        });
        self.chat_input = Some(input);
        self._chat_subscription = Some(sub);
    }

    fn send_message(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let channel_id = match &self.current_screen {
            Screen::Chat(ch) => ch.id.clone(),
            _ => return,
        };
        let text = self
            .chat_input
            .as_ref()
            .map(|e| e.read(cx).value().to_string())
            .unwrap_or_default();

        if text.trim().is_empty() {
            return;
        }
        let sender = self
            .discord_user
            .as_ref()
            .map(|u| SharedString::from(u.display_name().to_owned()))
            .unwrap_or_else(|| SharedString::from("You"));

        let sender_initial = SharedString::from(sender.chars().next().unwrap_or('?').to_string());
        let sender_avatar = self
            .discord_user
            .as_ref()
            .and_then(|u| u.avatar_url(128))
            .and_then(|url| self.get_image(&url));

        let (timestamp, timestamp_secs) = format_now();
        self.messages.entry(channel_id).or_default().push(ChatMessage {
            id: None,
            sender,
            sender_initial,
            sender_avatar,
            content: SharedString::from(text),
            timestamp,
            timestamp_secs,
        });

        self.chat_input = None;
        self._chat_subscription = None;
        cx.notify();
    }

    fn start_gateway(&mut self, cx: &mut Context<Self>) {
        let token = match self.session_manager.active() {
            Ok(s) => s.token().to_string(),
            Err(_) => return,
        };
        let rx = gateway::start(token);
        self._gateway_task = Some(cx.spawn(async move |handle, cx| {
            loop {
                cx.background_executor()
                    .spawn(async { std::thread::sleep(Duration::from_millis(50)) })
                    .await;
                let mut events = Vec::new();
                while let Ok(event) = rx.try_recv() {
                    events.push(event);
                }
                if handle
                    .update(cx, |view, cx| {
                        for event in events {
                            view.handle_gateway_event(event, cx);
                        }
                        view.tick(cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    fn handle_gateway_event(&mut self, event: GatewayEvent, cx: &mut Context<Self>) {
        match event {
            GatewayEvent::MessageCreate(msg) => {
                if let Some(ch) = self.typing.get_mut(&msg.channel_id) {
                    ch.remove(&msg.author.id);
                }
                let already_loaded = self
                    .messages
                    .get(&msg.channel_id)
                    .map(|msgs| msgs.iter().any(|m| m.id.as_deref() == Some(&msg.id)))
                    .unwrap_or(false);
                if !already_loaded {
                    let channel_id = msg.channel_id.clone();
                    let display_name = msg.author.display_name().to_string();
                    let initial = display_name.chars().next().unwrap_or('?').to_string();
                    let (timestamp, timestamp_secs) = format_snowflake(&msg.id);
                    let chat_msg = ChatMessage {
                        id: Some(msg.id),
                        sender: SharedString::from(display_name),
                        sender_initial: SharedString::from(initial),
                        sender_avatar: None,
                        content: SharedString::from(msg.content),
                        timestamp,
                        timestamp_secs,
                    };
                    self.messages.entry(channel_id.clone()).or_default().push(chat_msg);
                    if let Some(s) = self.channel_state.get(&channel_id) {
                        s.scroll_handle.scroll_to_bottom();
                    }
                }
                cx.notify();
            }

            GatewayEvent::TypingStart { channel_id, user_id } => {
                self.typing
                    .entry(channel_id)
                    .or_default()
                    .insert(user_id, Instant::now());
                cx.notify();
            }

            GatewayEvent::FriendPresences(presences) => {
                for p in presences {
                    self.presences.insert(p.user_id, p.status);
                }
                cx.notify();
            }

            GatewayEvent::PresenceUpdate(p) => {
                self.presences.insert(p.user_id, p.status);
                cx.notify();
            }

            GatewayEvent::MessageDelete { id, channel_id } => {
                if let Some(msgs) = self.messages.get_mut(&channel_id) {
                    let _ = (id, msgs);
                }
            }

            GatewayEvent::Error(e) => {
                self.error = Some(format!("Gateway: {e}"));
                cx.notify();
            }

            GatewayEvent::Reconnect | GatewayEvent::InvalidSession(_) => {
                eprintln!("[main] gateway reconnect requested — restarting");
                self.start_gateway(cx);
            }

            _ => {}
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let cutoff = Duration::from_secs(10);
        let mut any_active = false;

        for typists in self.typing.values_mut() {
            let before = typists.len();
            typists.retain(|_, t| now.duration_since(*t) < cutoff);
            if typists.len() != before {
                cx.notify();
            }
            if !typists.is_empty() {
                any_active = true;
            }
        }

        if any_active {
            cx.notify();
        }

        // Auto-load older messages when the user scrolls near the top.
        let load_channel: Option<String> = if let Screen::Chat(ref ch) = self.current_screen {
            let channel_id = ch.id.as_str();
            self.channel_state.get(channel_id).and_then(|state| {
                if state.loading || !state.has_more || state.oldest_id.is_none() {
                    return None;
                }
                let cooldown_ok = state
                    .load_cooldown_until
                    .map(|deadline| now >= deadline)
                    .unwrap_or(true);
                if !cooldown_ok {
                    return None;
                }
                // GPUI scroll: y=0 at top, y=-max at bottom (negative when scrolled down).
                // Only trigger within 80px of the top (offset close to 0 from below).
                if state.scroll_handle.offset().y >= px(-80.) {
                    Some(ch.id.clone())
                } else {
                    None
                }
            })
        } else {
            None
        };

        if let Some(channel_id) = load_channel {
            self.load_history(channel_id, cx);
        }
    }

    fn channel_status<'a>(&'a self, channel: &crate::api::DmChannel) -> &'a UserStatus {
        channel
            .recipients
            .as_ref()
            .and_then(|r| r.first())
            .and_then(|u| self.presences.get(&u.id))
            .unwrap_or(&UserStatus::Offline)
    }

    fn fetch_me(&mut self, cx: &mut Context<Self>) {
        let session = match self.session_manager.active() {
            Ok(s) => s.clone(),
            Err(e) => {
                self.error = Some(e.to_string());
                return;
            }
        };
        self._load_task = Some(cx.spawn(async move |handle, cx| {
            let result = cx.background_executor().spawn(async move { get_me(&session) }).await;
            handle
                .update(cx, |view, cx| match result {
                    Ok(user) => {
                        if let Some(url) = user.avatar_url(128) {
                            view.request_image(url, cx);
                        }
                        view.discord_user = Some(user);
                        cx.notify();
                    }
                    Err(e) => {
                        view.error = Some(e.to_string());
                        cx.notify();
                    }
                })
                .ok();
        }));
    }

    fn channels_list(&mut self, cx: &mut Context<Self>) {
        let session = match self.session_manager.active() {
            Ok(s) => s.clone(),
            Err(e) => {
                self.error = Some(e.to_string());
                return;
            }
        };
        self._dms_task = Some(cx.spawn(async move |handle, cx| {
            let result = cx.background_executor().spawn(async move { get_dms(&session) }).await;
            handle
                .update(cx, |view, cx| match result {
                    Ok(dms) => {
                        for channel in &dms {
                            if let Some(url) = channel.avatar_url(128) {
                                view.request_image(url, cx);
                            }
                        }
                        view.dms = dms;
                        cx.notify();
                    }
                    Err(e) => {
                        view.error = Some(e.to_string());
                        cx.notify();
                    }
                })
                .ok();
        }));
    }

    fn request_image(&mut self, url: String, cx: &mut Context<Self>) {
        if self.images.contains_key(&url) {
            return;
        }
        self.images.insert(url.clone(), CachedImage::Loading);
        let bg = cx.background_executor().clone();
        let url_clone = url.clone();
        cx.spawn(async move |handle, cx| {
            let result = bg.spawn(async move { fetch_image(&url_clone) }).await;
            handle
                .update(cx, |view, cx| {
                    match result {
                        Ok(image) => {
                            view.images.insert(url, CachedImage::Loaded(image));
                        }
                        Err(_) => {
                            view.images.insert(url, CachedImage::Failed);
                        }
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }

    fn get_image(&self, url: &str) -> Option<Arc<Image>> {
        match self.images.get(url)? {
            CachedImage::Loaded(img) => Some(img.clone()),
            _ => None,
        }
    }

    fn status_dot(
        cx: &mut App,
        status: &UserStatus,
        avatar_img: Option<Arc<Image>>,
        first_char: SharedString,
    ) -> AnyElement {
        let avatar = match avatar_img {
            Some(img) => Avatar::new().src(img).size(px(28.)).into_any_element(),
            None => Avatar::new().name(first_char).size(px(28.)).into_any_element(),
        };

        let color = match status {
            UserStatus::Online => hsla(137. / 360., 0.49, 0.45, 1.),
            UserStatus::Idle => hsla(38. / 360., 0.95, 0.55, 1.),
            UserStatus::Dnd => hsla(359. / 360., 0.82, 0.59, 1.),
            UserStatus::Offline => hsla(213. / 360., 0.10, 0.55, 1.),
        };

        div()
            .relative()
            .child(avatar)
            .child(
                div()
                    .absolute()
                    .bottom(px(-3.))
                    .right(px(-3.))
                    .w(px(15.))
                    .h(px(15.))
                    .rounded_full()
                    .flex_shrink_0()
                    .border_3()
                    .border_color(cx.theme().sidebar)
                    .bg(color)
                    .hover(|this| this.border_color(cx.theme().accent)),
            )
            .into_any_element()
    }

    fn build_footer(&self, cx: &Context<Self>) -> impl IntoElement {
        let content = match &self.discord_user {
            None if self.error.is_none() => h_flex()
                .gap_2()
                .items_center()
                .child(IconName::CircleUser)
                .when(!self.collapsed, |this| {
                    this.child(div().text_sm().text_color(cx.theme().muted_foreground).child("Loading"))
                }),

            None => h_flex()
                .gap_2()
                .items_center()
                .child(Avatar::new().placeholder(IconName::CircleUser).large())
                .when(!self.collapsed, |this| {
                    this.child(div().text_xs().text_color(cx.theme().danger_active).child("Error"))
                }),

            Some(user) => {
                let display_name = SharedString::from(user.display_name().to_owned());
                let username = user.username.clone();
                let avatar_img = user.avatar_url(128).and_then(|url| self.get_image(&url));

                h_flex()
                    .gap_2()
                    .items_center()
                    .h(px(32.))
                    .child(match avatar_img {
                        Some(img) if self.collapsed => Avatar::new().src(img).small(),
                        Some(img) => Avatar::new().src(img),
                        None if self.collapsed => Avatar::new().name(&display_name[..1]).small(),
                        None => Avatar::new().name(&display_name[..1]),
                    })
                    .when(!self.collapsed, |this| {
                        this.h(px(48.)).child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .text_sm()
                                        .text_color(cx.theme().foreground)
                                        .truncate()
                                        .child(SharedString::from(display_name)),
                                )
                                .when(!username.is_empty(), |this| {
                                    this.child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().secondary_foreground)
                                            .truncate()
                                            .child(SharedString::from(username)),
                                    )
                                }),
                        )
                    })
            }
        };
        SidebarFooter::new().child(content)
    }

    fn build_item(&self, channel: &DmChannel, cx: &mut Context<Self>) -> SidebarMenuItem {
        let name = SharedString::from(channel.display_name());
        let avatar_img = channel.avatar_url(128).and_then(|url| self.get_image(&url));
        let first_char = SharedString::from(name.chars().next().unwrap_or('?').to_string());
        let is_active = self.current_screen.active_channel_id() == Some(channel.id.as_str());
        let channel_for_click = channel.clone();

        let font_family = channel
            .recipients
            .as_ref()
            .and_then(|r| r.first())
            .and_then(|u| u.display_name_styles.as_ref())
            .map(|s| DiscordDisplayNameStyle::get_font_name_by_id(s.font_id))
            .filter(|f| !f.is_empty());

        let status = self.channel_status(channel).clone();

        SidebarMenuItem::new(name.clone())
            .when_some(font_family, |item, font| item.label_font_family(font))
            .prefix(move |_window, cx| Self::status_dot(cx, &status, avatar_img.clone(), first_char.clone()))
            .active(is_active)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_screen(Screen::Chat(channel_for_click.clone()), cx);
            }))
    }

    fn build_section(
        &self,
        title: &str,
        icon: IconName,
        channels: Vec<&DmChannel>,
        cx: &mut Context<Self>,
    ) -> SidebarMenuItem {
        let items: Vec<_> = channels.into_iter().map(|ch| self.build_item(ch, cx)).collect();
        SidebarMenuItem::new(title)
            .default_open(false)
            .click_to_toggle(false)
            .icon(icon)
            .children(items)
    }

    fn filter_channels<'a>(&self, channels: Vec<&'a DmChannel>) -> Vec<&'a DmChannel> {
        if self.search_query.is_empty() {
            return channels;
        }
        channels
            .into_iter()
            .filter(|ch| ch.display_name().to_lowercase().contains(&self.search_query))
            .collect()
    }

    fn dms_menu(&self, cx: &mut Context<Self>) -> SidebarMenu {
        let groups = ChannelGroups::from_channels(&self.dms);
        let mut menu = SidebarMenu::new();

        let dms = self.filter_channels(groups.direct_messages);
        if !dms.is_empty() {
            menu = menu.child(self.build_section("Direct Messages", IconName::Person, dms, cx));
        }
        let group_dms = self.filter_channels(groups.group_dms);
        if !group_dms.is_empty() {
            menu = menu.child(self.build_section("Group DMs", IconName::Group, group_dms, cx));
        }
        let lobbies = self.filter_channels(groups.lobbies);
        if !lobbies.is_empty() {
            menu = menu.child(self.build_section("Lobbies", IconName::Controller, lobbies, cx));
        }
        menu
    }

    fn guilds_menu(&self, cx: &mut Context<Self>) -> SidebarMenu {
        let groups = ChannelGroups::from_channels(&self.dms);
        let mut menu = SidebarMenu::new();
        for channel in self.filter_channels(groups.guild_channels) {
            menu = menu.child(self.build_item(channel, cx));
        }
        menu
    }

    fn build_home_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let dm_count = self.dms.len();
        v_flex()
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .gap_3()
            .p_8()
            .child(
                div()
                    .text_xl()
                    .font_bold()
                    .text_color(cx.theme().foreground)
                    .child("Litecord"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Select a conversation to start chatting."),
            )
            .when(dm_count > 0, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(SharedString::from(format!("{dm_count} conversations loaded"))),
                )
            })
            .into_any_element()
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_search_input(window, cx);

        if self.pending_send {
            self.pending_send = false;
            self.send_message(window, cx);
        }

        if matches!(self.current_screen, Screen::Chat(_)) {
            self.ensure_chat_input(window, cx);
        }

        let search_input = self.search_input.as_ref().unwrap().clone();
        let msg_colors = {
            let t = cx.theme();
            MessageColors {
                muted_foreground: t.muted_foreground,
                muted_hover: t.muted.opacity(0.4),
            }
        };

        let active_channel: Option<DmChannel> = match &self.current_screen {
            Screen::Chat(ch) => Some(ch.clone()),
            _ => None,
        };
        let header_title: SharedString = active_channel
            .as_ref()
            .map(|ch| SharedString::from(ch.display_name()))
            .unwrap_or_else(|| SharedString::from("Litecord"));

        let content_area: AnyElement = match active_channel {
            Some(ref channel) => {
                let messages = self.messages.get(&channel.id).map(Vec::as_slice).unwrap_or(&[]);
                let chat_input = self.chat_input.as_ref().unwrap().clone();
                let on_send = cx.listener(|this, _, window, cx| this.send_message(window, cx));

                let typing_names: Vec<String> = self
                    .typing
                    .get(&channel.id)
                    .map(|typists| {
                        typists
                            .keys()
                            .filter_map(|uid| {
                                channel
                                    .recipients
                                    .as_ref()
                                    .and_then(|r| r.iter().find(|u| &u.id == uid))
                                    .map(|u| u.display_name().to_string())
                                    .or_else(|| Some(uid.clone()))
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                let ch_state = self.channel_state.entry(channel.id.clone()).or_default();
                let history = HistoryProps {
                    has_more: ch_state.has_more,
                    loading: ch_state.loading,
                };
                let scroll_handle = ch_state.scroll_handle.clone();

                build_chat_content(
                    messages,
                    &chat_input,
                    &typing_names,
                    history,
                    &scroll_handle,
                    msg_colors,
                    on_send,
                    cx,
                )
            }
            None => self.build_home_content(cx),
        };

        let home_nav = SidebarGroup::new("").child(
            SidebarMenu::new().child(
                SidebarMenuItem::new("Home")
                    .icon(IconName::CircleUser)
                    .active(self.current_screen.is_home())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_screen(Screen::Home, cx);
                    })),
            ),
        );
        let dms_group = SidebarGroup::new("Private Messages").child(self.dms_menu(cx));
        let guilds_group = SidebarGroup::new("Guilds").child(self.guilds_menu(cx));

        let arch = div()
            .flex()
            .items_stretch()
            .justify_center()
            .flex_1() // fills remaining height inside body()'s flex_col after TitleBar
            .min_h_0() // allows the flex child to shrink below content size
            .bg(cx.theme().background)
            .child(
                Sidebar::new("sidebar")
                    .collapsed(self.collapsed)
                    .collapsible(true)
                    .size(px(260.))
                    .h_full()
                    .header(SidebarHeader::new().child(Input::new(&search_input)))
                    .child(home_nav)
                    .child(dms_group)
                    .child(guilds_group)
                    .footer(self.build_footer(cx)),
            )
            .child(
                v_flex()
                    .flex_1() // fills remaining horizontal space next to sidebar
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap_3()
                            .px_4()
                            .py_3()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(
                                SidebarToggleButton::new()
                                    .collapsed(self.collapsed)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.collapsed = !this.collapsed;
                                        cx.notify();
                                    })),
                            )
                            .child(div().font_bold().child(header_title)),
                    )
                    .when_some(self.error.clone(), |this, msg| {
                        this.child(
                            div()
                                .flex_shrink_0()
                                .px_4()
                                .py_2()
                                .text_sm()
                                .text_color(cx.theme().danger_active)
                                .child(SharedString::from(msg)),
                        )
                    })
                    .child(content_area),
            );

        body(arch, "Litecord - Home", cx)
    }
}
