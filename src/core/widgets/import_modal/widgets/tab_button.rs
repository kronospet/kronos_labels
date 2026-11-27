use iced::widget::{button, container, text};
use iced::{Background, Color, Font, Shadow, Widget, border, color, font};

use crate::core::widgets::import_modal::models::{ImportTab, Message};

pub fn tab_button<'a>(
    label: &'a str,
    tab: ImportTab,
    is_active: bool,
    is_left: bool,
) -> impl Widget<Message> + 'a {
    let text_color = if is_active {
        color!(0x0d1716)
    } else {
        color!(0x5f6b6b)
    };

    let font_weight = if is_active {
        font::Weight::Bold
    } else {
        font::Weight::Medium
    };

    let border_radius = if is_left {
        border::rounded(border::left(16))
    } else {
        border::rounded(border::right(16))
    };

    button(
        container(
            text(label)
                .size(13)
                .color(text_color)
                .font(Font {
                    weight: font_weight,
                    ..Default::default()
                }),
        )
        .padding([6, 18]),
    )
    .on_press(Message::SelectTab(tab))
    .style(move |_theme, status| {
        let bg = if is_active {
            color!(0xffffff)
        } else {
            match status {
                button::Status::Hovered => color!(0xeef3f2),
                _ => Color::TRANSPARENT,
            }
        };

        let border = if is_active {
            border_radius.color(color!(0xcad5d2)).width(1.0)
        } else {
            border_radius
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border,
            shadow: Shadow::default(),
            snap: true,
        }
    })
}

