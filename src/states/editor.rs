use std::ffi;
use std::path::{Path, PathBuf};

use iced::Font;
use iced::Length::Fill;
use iced::{Element, widget::text_editor};
use iced_highlighter::Theme;

use crate::{Message, styles};

#[derive(Debug)]
pub struct Editor {
    pub file: Option<PathBuf>,
    pub contents: text_editor::Content,
    theme: Theme,
}

impl Default for Editor {
    fn default() -> Self {
        let theme = Theme::Base16Ocean;
        Self {
            file: None,
            contents: text_editor::Content::new(),
            theme,
        }
    }
}

impl Editor {
    pub fn view(&self) -> Element<'_, Message> {
        let main_content = text_editor(&self.contents)
            .highlight(
                self.file
                    .as_deref()
                    .and_then(Path::extension)
                    .and_then(ffi::OsStr::to_str)
                    .unwrap_or("rs"),
                self.theme,
            )
            .font(Font::with_name("FiraCode Nerd Font"))
            .height(Fill)
            .style(styles::main_style())
            .padding(16);

        main_content.into()
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }
}
