use iced::Background;
use iced::Font;
use iced::Length;
use iced::Shadow;
use iced::Widget;
use iced::alignment;
use iced::border;
use iced::color;
use iced::font;
use iced::widget::{button, container, row, space, text};

use crate::core::editor::models::{Message, State, Tab};
use crate::core::icons;

pub fn tab_bar(state: &State) -> impl Widget<Message> {
    container(
        row![
            tab_button(
                icons::code(),
                "Código",
                Tab::Code,
                state.active_tab == Tab::Code,
            ),
            space().width(Length::Fixed(8.0)),
            tab_button(
                icons::eye(),
                "Visualização",
                Tab::Preview,
                state.active_tab == Tab::Preview,
            ),
        ]
        .align_y(alignment::Vertical::Center),
    )
    .padding([8, 12])
}

fn tab_button<'a>(
    icon: text::Text<'a>,
    label: &'a str,
    tab: Tab,
    is_active: bool,
) -> impl Widget<Message> + 'a {
    let text_color = if is_active {
        color!(0x035247)
    } else {
        color!(0x525e5e)
    };

    let icon_color = if is_active {
        color!(0x007b67)
    } else {
        color!(0x5f6b6b)
    };

    let font_weight = if is_active {
        font::Weight::Bold
    } else {
        font::Weight::Medium
    };

    button(
        row![
            icon.size(16).color(icon_color),
            space().width(Length::Fixed(8.0)),
            text(label)
                .size(14)
                .color(text_color)
                .font(Font {
                    weight: font_weight,
                    ..Default::default()
                }),
        ]
        .align_y(alignment::Vertical::Center),
    )
    .padding([8, 14])
    .on_press_maybe((!is_active).then_some(Message::SelectTab(tab)))
    .style(move |_theme, status| {
        if is_active {
            let bg = match status {
                button::Status::Hovered => color!(0xd5eae4),
                button::Status::Pressed => color!(0xc4e2da),
                _ => color!(0xe6f2ef),
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color,
                border: border::rounded(8).color(color!(0x82bfb3)).width(1.0),
                shadow: Shadow::default(),
                snap: true,
            }
        } else {
            let bg = match status {
                button::Status::Hovered => Some(Background::Color(color!(0xeef3f2))),
                button::Status::Pressed => Some(Background::Color(color!(0xdfe6e5))),
                _ => None,
            };
            button::Style {
                background: bg,
                text_color,
                border: border::rounded(8),
                shadow: Shadow::default(),
                snap: true,
            }
        }
    })
}

