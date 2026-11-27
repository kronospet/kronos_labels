use crate::core::navbar::models::{Message, State};
use iced::{
    Length, Widget, border, color,
    widget::{container, text},
};

pub fn render<'a>(_state: &State) -> impl Widget<Message> + 'a {
    container(text(concat!("v", env!("CARGO_PKG_VERSION"))).size(9).center())
        .width(Length::Shrink)
        .height(Length::Shrink)
        .padding([2, 8])
        .style(|_theme| {
            container::Style::default()
                .background(color!(0xe2f0ec)) // Fundo verde/menta bem claro
                .color(color!(0x046659)) // Cor do texto verde-azulado escuro
                .border(
                    border::rounded(10) // Raio do arredondamento (pílula)
                        .color(color!(0xaad4cb)) // Borda sutil
                        .width(1.0),
                )
        })
}
