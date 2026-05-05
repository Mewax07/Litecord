use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder};
use litecord_comp::{
    ActiveTheme, Button, IconName, Selectable, Sidebar, SidebarCollapsible, SidebarFooter, SidebarGroup, SidebarHeader,
    SidebarMenu, SidebarMenuItem, SidebarToggleButton, Sizable, StyledExt, body, h_flex, v_flex,
};

use crate::api::SessionManager;

pub struct MainView {
    collapsible: SidebarCollapsible,
    collapsed: bool,

    session_manager: SessionManager,
    error: Option<String>,
}

impl MainView {
    pub fn new(session_manager: SessionManager, _cx: &mut Context<Self>) -> Self {
        Self {
            collapsible: SidebarCollapsible::Icon,
            collapsed: false,

            session_manager,
            error: None,
        }
    }

    fn menu() -> SidebarMenu {
        SidebarMenu::new().children([
            SidebarMenuItem::new("Kuffarx3").icon(IconName::Check).active(true),
            SidebarMenuItem::new("Dr_r4t").icon(IconName::Close),
            SidebarMenuItem::new("Projects")
                .icon(IconName::Eye)
                .default_open(true)
                .click_to_toggle(true)
                .children([
                    SidebarMenuItem::new("Account"),
                    SidebarMenuItem::new("Settings"),
                    SidebarMenuItem::new("Marketing"),
                ]),
        ])
    }

    fn mode_button(
        &self,
        id: &'static str,
        label: &'static str,
        mode: SidebarCollapsible,
        cx: &mut Context<Self>,
    ) -> Button {
        Button::new(id)
            .label(label)
            .small()
            .selected(self.collapsible == mode)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.collapsible = mode;
                cx.notify();
            }))
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let icon_collapsed = self.collapsed && self.collapsible == SidebarCollapsible::Icon;
        let show_toggle = self.collapsible != SidebarCollapsible::None;

        let arch = div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .bg(cx.theme().background)
            .child(
                Sidebar::new("sidebar")
                    .collapsible(self.collapsible)
                    .collapsed(self.collapsed)
                    .header(
                        SidebarHeader::new()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size_8()
                                    .flex_shrink_0()
                                    .rounded(cx.theme().radius)
                                    .bg(cx.theme().sidebar_primary)
                                    .text_color(cx.theme().sidebar_primary_foreground)
                                    .when(icon_collapsed, |this| {
                                        this.size_4()
                                            .bg(cx.theme().transparent)
                                            .text_color(cx.theme().foreground)
                                    }),
                            )
                            .when(!icon_collapsed, |this| {
                                this.child(
                                    v_flex()
                                        .flex_1()
                                        .overflow_hidden()
                                        .child("Acme Inc")
                                        .child(div().text_xs().child("Enterprise")),
                                )
                            }),
                    )
                    .child(SidebarGroup::new("Application").child(Self::menu()))
                    .footer(
                        SidebarFooter::new().child(
                            h_flex()
                                .gap_2()
                                .child(IconName::CircleUser)
                                .when(!icon_collapsed, |this| this.child("Jason Lee")),
                        ),
                    ),
            )
            .child(
                v_flex().h_full().flex_1().min_w_0().gap_4().p_4().child(
                    h_flex()
                        .items_center()
                        .gap_3()
                        .when(show_toggle, |this| {
                            this.child(
                                SidebarToggleButton::new()
                                    .collapsed(icon_collapsed)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.collapsed = !this.collapsed;
                                        cx.notify();
                                    })),
                            )
                        })
                        .child(div().font_bold().child("Sidebar collapsible modes")),
                ),
            );

        body(arch, "Litecord - Home (Discord alternative low RAM)", cx)
    }
}
