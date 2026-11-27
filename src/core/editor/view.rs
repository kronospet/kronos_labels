use iced::widget::{column, container, rule, row};
use iced::widget::text;
use iced::widget::space;
use iced::{Length, Widget, alignment, border, color};

use crate::core::editor::code;
use crate::core::editor::models::{Message, State, Tab};
use crate::core::editor::preview;
use crate::core::editor::widgets::tab_bar::tab_bar;
use crate::core::icons::code;

pub fn view(state: &State) -> impl Widget<Message> {
    editor(state)
}

fn editor(state: &State) -> impl Widget<Message> {
    let header = tab_bar(state);

    let body = match state.active_tab {
        Tab::Code => code::view::view(state).boxed(),
        Tab::Preview => preview::view::view(state).boxed(),
    };

    container(
        column![
            row![
                code().size(24).color(color!(0x007b67)),
                space().width(Length::Fixed(5.0)),
                text("EDITOR").size(14).color(color!(0x5f6b6b)),
            ]
            .align_y(alignment::Vertical::Center),
            rule::horizontal(1).style(|_theme| rule::Style {
                color: color!(0xe3e8e7),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),
            header, 
            body
            ]
            .width(Length::Fill)
            .height(Length::Fill)
        )
        .width(Length::FillPortion(60))
        .height(Length::Fill)
        .padding(5)
        .style(|_theme| {
            container::Style::default()
                .background(color!(0xfefefe))
                .border(border::rounded(10).color(color!(0xd2dcd9)).width(1.0))
        })
}
