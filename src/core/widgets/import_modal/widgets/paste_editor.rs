use iced::widget::{container, row, scrollable, text, text_editor};
use iced::{Background, Border, Element, Font, Length, Widget, alignment, border, color};

use super::highlighters::{CsvParser, ZplParser, csv_highlight, zpl_highlight};
use crate::core::widgets::import_modal::models::{ImportConfig, ImportKind, Message, State};

pub fn paste_editor<'a>(state: &'a State, config: ImportConfig) -> impl Widget<Message> + 'a {
    let line_numbers = container(
        text(&state.cached_line_numbers)
            .font(Font::MONOSPACE)
            .size(13)
            .line_height(1.5)
            .color(color!(0x7a7c74))
            .align_x(alignment::Horizontal::Right),
    )
    .padding([10, 12]);

    let base_editor = text_editor(&state.content)
        .placeholder(config.placeholder)
        .on_action(Message::EditorAction)
        .font(Font::MONOSPACE)
        .size(13)
        .line_height(1.5)
        .padding(10)
        .wrapping(text::Wrapping::None)
        .height(Length::Shrink)
        .style(|_theme, _status| text_editor::Style {
            background: Background::Color(color!(0x262820)),
            border: Border::default(),
            placeholder: color!(0x7a7c74),
            value: color!(0xfffff8),
            selection: color!(0x485236),
        });

    let input: Element<'_, Message> = match config.kind {
        ImportKind::Templates => {
            base_editor.highlight_with::<ZplParser>((), zpl_highlight).boxed()
        }
        ImportKind::Datasets => {
            base_editor.highlight_with::<CsvParser>((), csv_highlight).boxed()
        }
    };

    container(
        scrollable(
            row![line_numbers, input]
                .width(Length::Fill)
                .height(Length::Shrink)
                .align_y(alignment::Vertical::Top),
        )
        .smooth_scroll(false)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(crate::core::widgets::dark_scrollbar_style),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_theme| {
        container::Style::default()
            .background(color!(0x262820))
            .border(border::rounded(8))
    })
}
