use iced::{
    Border, Color, Shadow, Theme,
    widget::{
        container::Style,
        text_editor::{self, Status},
    },
};

pub fn sidebar_style(theme: &Theme) -> Style {
    let palette = theme.extended_palette();
    Style {
        background: Some(Color::from_rgb8(17, 17, 27).into()),
        border: Border::default().rounded(12),
        shadow: Shadow::default(),
        text_color: palette.background.base.text.into(),
    }
}

pub fn main_style() -> impl Fn(&Theme, Status) -> text_editor::Style {
    |theme, status| {
        let palette = theme.extended_palette();

        text_editor::Style {
            background: match status {
                _ => palette.background.base.color.into(),
            },
            border: Border::default().rounded(16),
            placeholder: palette.background.base.color.into(),
            icon: palette.background.base.color.into(),
            value: palette.primary.base.color.into(),
            selection: palette.secondary.weak.color.into(),
        }
    }
}

pub fn header_style(theme: &Theme) -> Style {
    let palette = theme.extended_palette();
    Style {
        background: Some(Color::from_rgb8(30, 30, 46).into()),
        border: Border::default().rounded(12),
        shadow: Shadow::default(),
        text_color: palette.background.base.text.into(),
    }
}
