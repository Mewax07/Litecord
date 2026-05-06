use std::{collections::HashMap, sync::Arc};

use gpui::{
    Context, FontWeight, Image, IntoElement, ParentElement, Render, SharedString, Styled, Task, Window, div,
    prelude::FluentBuilder, px,
};
use litecord_comp::{
    ActiveTheme, Avatar, IconName, Sidebar, SidebarFooter, SidebarGroup, SidebarMenu, SidebarMenuItem,
    SidebarToggleButton, Sizable, StyledExt, body, h_flex, v_flex,
};

use crate::api::{
    CachedImage, ChannelGroups, DiscordDisplayNameStyleStructure, DiscordUser, DmChannel, SessionManager, fetch_image,
    get_dms, get_me,
};

pub struct MainView {
    collapsed: bool,

    dms: Vec<DmChannel>,
    images: HashMap<String, CachedImage>,

    _load_task: Option<Task<()>>,
    _dms_task: Option<Task<()>>,

    discord_user: Option<DiscordUser>,

    session_manager: SessionManager,
    error: Option<String>,
}

impl MainView {
    pub fn new(session_manager: SessionManager, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            collapsed: false,
            dms: vec![],
            images: HashMap::new(),
            _load_task: None,
            _dms_task: None,
            discord_user: None,
            session_manager,
            error: None,
        };
        view.fetch_me(cx);
        view.channels_list(cx);
        view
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

    fn build_footer(&self, cx: &Context<Self>) -> impl IntoElement {
        let content = match &self.discord_user {
            None if self.error.is_none() => {
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(IconName::CircleUser)
                    .when(!self.collapsed, |this| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("Chargement..."),
                        )
                    })
            }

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

    fn build_item(&self, channel: &DmChannel) -> SidebarMenuItem {
        let name = SharedString::from(channel.display_name());
        let avatar_img = channel.avatar_url(128).and_then(|url| self.get_image(&url));
        let first_char = SharedString::from(name.chars().next().unwrap_or('?').to_string());

        let font_family = channel
            .recipients
            .as_ref()
            .and_then(|r| r.first())
            .and_then(|u| u.display_name_styles.as_ref())
            .map(|s| DiscordDisplayNameStyleStructure::get_font_name_by_id(s.font_id))
            .filter(|f| !f.is_empty());

        SidebarMenuItem::new(name.clone())
            .when_some(font_family, |item, font| item.label_font_family(font))
            .prefix(move |_window, _cx| match avatar_img.clone() {
                Some(img) => Avatar::new().src(img).small().into_any_element(),
                None => Avatar::new().name(first_char.clone()).small().into_any_element(),
            })
    }

    fn build_section(&self, title: &str, icon: IconName, channels: Vec<&DmChannel>) -> SidebarMenuItem {
        SidebarMenuItem::new(title)
            .default_open(false)
            .click_to_toggle(false)
            .icon(icon)
            .children(channels.into_iter().map(|channel| self.build_item(channel)))
    }

    fn dms_menu(&self) -> SidebarMenu {
        let groups = ChannelGroups::from_channels(&self.dms);

        let mut menu = SidebarMenu::new();

        if !groups.direct_messages.is_empty() {
            menu = menu.child(self.build_section("Direct Messages", IconName::Person, groups.direct_messages));
        }

        if !groups.group_dms.is_empty() {
            menu = menu.child(self.build_section("Group DMs", IconName::Group, groups.group_dms));
        }

        if !groups.lobbies.is_empty() {
            menu = menu.child(self.build_section("Lobbies", IconName::Controller, groups.lobbies));
        }

        menu
    }

    fn guilds_menu(&self) -> SidebarMenu {
        let groups = ChannelGroups::from_channels(&self.dms);
        let mut menu = SidebarMenu::new();
        for channel in groups.guild_channels {
            menu = menu.child(self.build_item(channel));
        }
        menu
    }
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let arch = div()
            .flex()
            .items_center()
            .justify_center()
            .h_full()
            .bg(cx.theme().background)
            .child(
                Sidebar::new("sidebar")
                    .collapsed(self.collapsed)
                    .collapsible(true)
                    .size(px(260.))
                    .h_full()
                    .child(SidebarGroup::new("Private Messages").child(self.dms_menu()))
                    .child(SidebarGroup::new("Guilds").child(self.guilds_menu()))
                    .footer(self.build_footer(cx)),
            )
            .child(
                v_flex()
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .gap_4()
                    .p_4()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_3()
                            .child(
                                SidebarToggleButton::new()
                                    .collapsed(self.collapsed)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.collapsed = !this.collapsed;
                                        cx.notify();
                                    })),
                            )
                            .child(div().font_bold().child("Litecord")),
                    )
                    .when_some(self.error.clone(), |this, msg| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().danger_active)
                                .child(SharedString::from(msg)),
                        )
                    }),
            );

        body(arch, "Litecord - Home", cx)
    }
}
