use iced::{
    Border, Shadow, Theme,
    widget::button::{Status, Style},
};

pub fn primary_button_style(theme: &Theme, status: Status) -> Style {
    let palette = theme.extended_palette();

    Style {
        background: Some(match status {
            Status::Hovered => palette.primary.weak.color.into(),
            Status::Pressed => palette.primary.strong.color.into(),
            _ => palette.primary.base.color.into(),
        }),
        border: Border::default().rounded(8),
        shadow: Shadow::default(),
        text_color: palette.primary.base.text,
    }
}
