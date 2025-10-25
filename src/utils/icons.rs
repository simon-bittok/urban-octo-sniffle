use iced::{Element, Font, widget::text};

use crate::Message;

fn icon<'a>(code_point: char) -> Element<'a, Message> {
    const ICON_FONT: Font = Font::with_name("jade-icons");

    text(code_point).font(ICON_FONT).into()
}

pub fn open_icon<'a>() -> Element<'a, Message> {
    icon('\u{F068}')
}

pub fn save_icon<'a>() -> Element<'a, Message> {
    icon('\u{E805}')
}

pub fn settings_icon<'a>() -> Element<'a, Message> {
    icon('\u{E806}')
}

pub fn new_file_icon<'a>() -> Element<'a, Message> {
    icon('\u{F0C5}')
}
