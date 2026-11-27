use crate::core::{
    icons,
    navbar::models::{Message, State},
};
use iced::{
    Length, Widget, border, color,
    widget::{button, container},
};

pub fn render<'a>(state: &State) -> impl Widget<Message> + 'a {
    let icon = if state.is_maximized {
        icons::copy()
    } else {
        icons::square()
    };

    button(
        container(icon.size(15))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .on_press(Message::Maximize)
    .width(Length::Fixed(32.0))
    .height(Length::Fixed(32.0))
    .padding(0)
    .style(|_theme, status| {
        let (bg, border_col, icon_col) = match status {
            button::Status::Hovered => (color!(0xe6f2ef), color!(0xaad4cb), color!(0x007b67)),
            button::Status::Pressed => (color!(0xd5eae4), color!(0xaad4cb), color!(0x007b67)),
            _ => (color!(0xf6f9f8), color!(0xdfe6e5), color!(0x434f4f)),
        };

        button::Style {
            background: Some(bg.into()),
            text_color: icon_col,
            border: border::rounded(8).color(border_col).width(1.0),
            ..button::Style::default()
        }
    })
}
