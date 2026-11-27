use iced::alignment;
use iced::overlay::menu;
use iced::widget::column;
use iced::widget::space;
use iced::widget::text;
use iced::widget::{pick_list, row};
use iced::{Length, Widget, border, color};

use crate::core::controls::models::{Message, PrinterOption, State};
use crate::core::icons;

pub fn printers_dropdown(state: &State) -> impl Widget<Message> {
    // IMPRESSORA
    let printers_dropdown = pick_list(
        state.printer.as_ref(),
        &state.available_printers[..],
        PrinterOption::to_string,
    )
    .placeholder("Selecione a impressora...")
    .on_select(Message::PrinterSelected)
    .width(Length::Fixed(180.0))
    .style(|theme, status| {
        let mut style = pick_list::default(theme, status);
        style.background = match status {
            pick_list::Status::Hovered => color!(0xf6f9f8).into(),
            _ => color!(0xffffff).into(),
        };
        let border_color = match status {
            pick_list::Status::Hovered | pick_list::Status::Opened { .. } => color!(0x007b67),
            _ => color!(0xdfe6e5),
        };
        style.border = border::rounded(8).color(border_color).width(1.0);
        style.text_color = color!(0x1b2625);
        style.handle_color = color!(0x007b67);
        style
    })
    .menu_style(|theme| {
        let mut style = menu::default(theme);
        style.background = color!(0xffffff).into();
        style.border = border::rounded(8).color(color!(0xc5d0cf)).width(1.0);
        style.text_color = color!(0x1b2625);
        style.selected_background = color!(0x007b67).into();
        style.selected_text_color = color!(0xffffff);
        style
    });

    column![
        printers_dropdown,
        space().height(Length::Fixed(6.0)),
        row![
            icons::printer().size(20).color(color!(0x007b67)),
            space().width(Length::Fixed(6.0)),
            text("IMPRESSORA").size(13).color(color!(0x5f6b6b)),
        ]
        .align_y(alignment::Vertical::Center),
    ]
}
