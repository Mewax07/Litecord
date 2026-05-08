use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, App, ClickEvent, Entity, InteractiveElement, IntoElement, ParentElement, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder,
};
use litecord_comp::{
    ActiveTheme, Button, ButtonVariants, IconName, Input, InputState, Sizable, StyledExt, h_flex, v_flex,
};

use super::message::{ChatMessage, MessageColors, day_label, render_message, unix_day};

fn typing_dots() -> &'static str {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    match (ms / 500) % 3 {
        0 => "●",
        1 => "● ●",
        _ => "● ● ●",
    }
}

fn day_separator(label: SharedString, cx: &App) -> AnyElement {
    h_flex()
        .items_center()
        .gap_3()
        .px_4()
        .py_3()
        .child(div().flex_1().h(gpui::px(1.)).bg(cx.theme().border))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .flex_shrink_0()
                .child(label),
        )
        .child(div().flex_1().h(gpui::px(1.)).bg(cx.theme().border))
        .into_any_element()
}

pub struct HistoryProps {
    pub has_more: bool,
    pub loading: bool,
}

pub fn build_chat_content(
    messages: &[ChatMessage],
    chat_input: &Entity<InputState>,
    typing_names: &[String],
    history: HistoryProps,
    scroll_handle: &ScrollHandle,
    on_load_more: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    msg_colors: MessageColors,
    on_send: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &mut App,
) -> AnyElement {
    let mut rendered: Vec<AnyElement> = Vec::with_capacity(messages.len() + 4);
    let mut prev_day: Option<u64> = None;

    for (ix, msg) in messages.iter().enumerate() {
        let msg_day = unix_day(msg.timestamp_secs);

        if prev_day.map(|d| d != msg_day).unwrap_or(true) {
            rendered.push(day_separator(day_label(msg.timestamp_secs), cx));
        }
        prev_day = Some(msg_day);

        let is_continuation = ix > 0
            && prev_day == Some(msg_day)
            && msg.is_continuation_of(&messages[ix - 1]);
        rendered.push(render_message(msg, ix, is_continuation, msg_colors));
    }

    let history_header: AnyElement = if history.loading {
        h_flex()
            .justify_center()
            .py_3()
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("Chargement des anciens messages…"),
            )
            .into_any_element()
    } else if history.has_more {
        h_flex()
            .justify_center()
            .py_2()
            .child(
                Button::new("load-more")
                    .ghost()
                    .compact()
                    .label("↑ Charger les anciens messages")
                    .on_click(on_load_more),
            )
            .into_any_element()
    } else {
        h_flex()
            .justify_center()
            .py_3()
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("─── Début de la conversation ───"),
            )
            .into_any_element()
    };

    let typing_label: Option<AnyElement> = if typing_names.is_empty() {
        None
    } else {
        let label = match typing_names {
            [a] => format!("{a} est en train d'écrire"),
            [a, b] => format!("{a} et {b} écrivent"),
            [a, b, c] => format!("{a}, {b} et {c} écrivent"),
            _ => "Plusieurs personnes écrivent".to_string(),
        };
        Some(
            h_flex()
                .items_center()
                .gap_1p5()
                .px_3()
                .py_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().accent)
                        .font_bold()
                        .child(SharedString::from(typing_dots())),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(SharedString::from(label)),
                )
                .into_any_element(),
        )
    };

    v_flex()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(
            div()
                .id("messages-area")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(scroll_handle)
                .flex()
                .flex_col()
                .py_2()
                .child(history_header)
                .children(rendered),
        )
        .when_some(typing_label, |this: gpui::Div, label| this.child(label))
        .child(
            div()
                .flex_shrink_0()
                .px_3()
                .py_2()
                .border_t_1()
                .border_color(cx.theme().border)
                .child(
                    Input::new(chat_input)
                        .prefix(Button::new("chat-mic").ghost().compact().icon(IconName::Mic))
                        .suffix(
                            Button::new("chat-send")
                                .ghost()
                                .compact()
                                .icon(IconName::ChevronRight)
                                .on_click(on_send),
                        ),
                ),
        )
        .into_any_element()
}
