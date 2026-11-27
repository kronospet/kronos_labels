use iced::widget::{button, center, column, container, mouse_area, opaque, row, space, text};
use iced::{Element, Font, Length, Shadow, Widget, alignment, border, color, font};

use super::models::{ImportConfig, ImportTab, Message, State};
use super::widgets::dropzone::dropzone;
use super::widgets::paste_editor::paste_editor;
use super::widgets::tab_button::tab_button;
pub use super::widgets::upload_button::upload_button;
use crate::core::icons::arrow_down_to_line;

pub fn view<'a>(state: &'a State, config: ImportConfig) -> impl Widget<Message> + 'a {
    // 1. Título dinâmico ("Importar Etiqueta" ou "Importar Base de Dados") e botão fechar
    let title = text(config.title)
        .size(22)
        .font(Font {
            weight: font::Weight::Bold,
            ..Default::default()
        })
        .color(color!(0x0d1716));

    let close_btn = button(
        container(crate::core::icons::x().size(18).color(color!(0x5f6b6b)))
            .center_x(Length::Shrink)
            .center_y(Length::Shrink),
    )
    .padding(6)
    .on_press_maybe((!state.is_importing).then_some(Message::Close))
    .style(|_theme, status| {
        let bg = match status {
            button::Status::Hovered => Some(color!(0xdfe6e5).into()),
            button::Status::Pressed => Some(color!(0xc5d0cf).into()),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: color!(0x5f6b6b),
            border: border::rounded(8),
            ..Default::default()
        }
    });

    let header = iced::widget::stack![
        container(title)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Shrink),
        container(close_btn)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Right),
    ];

    // 2. Segmented control / Tabs: "Colar conteúdo" | "Importar arquivo"
    let tabs = container(
        row![
            tab_button(
                "Colar conteúdo",
                ImportTab::Paste,
                state.active_tab == ImportTab::Paste,
                true,
            ),
            container(space().width(Length::Fixed(1.0)).height(Length::Fixed(18.0)))
                .style(|_theme| container::Style::default().background(color!(0xc5d0cf))),
            tab_button(
                "Importar arquivo",
                ImportTab::File,
                state.active_tab == ImportTab::File,
                false,
            ),
        ]
        .align_y(alignment::Vertical::Center),
    )
    .padding(3)
    .style(|_theme| {
        container::Style::default()
            .background(color!(0xdfe6e5))
            .border(border::rounded(20))
    });

    // 3. Área Central (Editor parametrizado ou Dropzone parametrizado)
    let body_content: Element<'_, Message> = match state.active_tab {
        ImportTab::Paste => paste_editor(state, config).boxed(),
        ImportTab::File => dropzone(state, config).boxed(),
    };

    // 4. Botão "Importar" no rodapé
    let import_label = if state.is_importing {
        "Importando..."
    } else {
        "Importar"
    };
    let import_button = button(
        container(
            row![
                arrow_down_to_line().size(18).color(color!(0xffffff)),
                space().width(Length::Fixed(10.0)),
                text(import_label)
                    .size(15)
                    .color(color!(0xffffff))
                    .font(iced::Font {
                        weight: font::Weight::Bold,
                        ..Default::default()
                    }),
            ]
        )
        .center_x(Length::Fill),
    )
    .width(Length::Fixed(140.0))
    .padding([9, 20])
    .on_press_maybe((!state.is_importing).then_some(Message::ImportPressed))
    .style(|_theme, status| {
        let background = match status {
            button::Status::Hovered => color!(0x046659),
            button::Status::Pressed => color!(0x035247),
            _ => color!(0x007b67),
        };

        button::Style {
            background: Some(background.into()),
            text_color: color!(0xffffff),
            border: border::rounded(10),
            shadow: Shadow::default(),
            snap: true,
        }
    });

    let error_banner: Element<'_, Message> = if let Some(err) = &state.file_error {
        container(
            row![
                crate::core::icons::circle_alert()
                    .size(15)
                    .color(color!(0xdc2626)),
                space().width(Length::Fixed(8.0)),
                text(err).size(12).color(color!(0xb91c1c)),
            ]
            .align_y(alignment::Vertical::Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(|_theme| {
            container::Style::default()
                .background(color!(0xfee2e2))
                .border(border::rounded(8).color(color!(0xfca5a5)).width(1.0))
        })
        .boxed()
    } else {
        space().height(Length::Fixed(0.0)).boxed()
    };

    let dialog_card = container(
        column![
            // Topo: Título centralizado + botão fechar
            header,
            space().height(Length::Fixed(16.0)),
            // Abas centralizadas
            container(tabs)
                .width(Length::Fill)
                .center_x(Length::Fill),
            space().height(Length::Fixed(16.0)),
            // Área de Conteúdo
            container(body_content)
                .width(Length::Fill)
                .height(Length::Fixed(320.0)),
            space().height(Length::Fixed(10.0)),
            error_banner,
            space().height(Length::Fixed(10.0)),
            // Botão Importar centralizado
            container(import_button)
                .width(Length::Fill)
                .center_x(Length::Fill),
        ]
        .width(Length::Fixed(640.0)),
    )
    .padding(24)
    .style(|_theme| {
        container::Style::default()
            .background(color!(0xf6f9f8))
            .border(border::rounded(16).color(color!(0xc5d0cf)).width(1.5))
    });

    let backdrop = mouse_area(
        center(opaque(dialog_card)).style(|_theme| {
            container::Style::default().background(color!(0x000000, 0.45))
        }),
    );
    let backdrop = if !state.is_importing {
        backdrop.on_press(Message::Close)
    } else {
        backdrop
    };

    opaque(backdrop)
}
