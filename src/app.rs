use iced::{
    Alignment, Element,
    Length::Fill,
    Task, Theme,
    widget::{button, column, container, horizontal_rule, row, text, text_editor, vertical_rule},
};

use crate::{Message, states::Editor, styles, utils};

#[derive(Debug)]
pub struct App {
    editor: Editor,
}

impl App {
    pub fn new() -> Self {
        Self {
            editor: Editor::default(),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenNote => Task::perform(utils::open_file(), Message::NoteSelected),
            Message::NoteSelected(Some(path_buf)) => {
                Task::perform(utils::load_file(path_buf), Message::NoteLoaded)
            }
            Message::NoteSelected(None) => Task::none(),
            Message::NoteLoaded(Ok((content, path))) => {
                self.editor.file = Some(path);
                self.editor.contents = text_editor::Content::with_text(&content);

                Task::none()
            }
            Message::NoteLoaded(Err(err)) => {
                eprintln!("Error loading note {err}");
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let top_bar = container(
            row![
                button(row![utils::new_file_icon(), text("New")].spacing(4))
                    .style(styles::primary_button_style),
                button(row![utils::open_icon(), text("Open")].spacing(4))
                    .style(styles::primary_button_style)
                    .on_press(Message::OpenNote),
                button(row![utils::save_icon(), text("Save")].spacing(4))
                    .style(styles::primary_button_style),
                button(row![utils::settings_icon(), text("Settings")].spacing(4))
                    .style(styles::primary_button_style),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding(8)
        .width(Fill)
        .style(styles::header_style);

        let side_bar = container(text("Sidebar"))
            .width(280)
            .height(Fill)
            .padding(8)
            .style(styles::sidebar_style);

        let main_content = self.editor.view();

        container(column![
            top_bar,
            horizontal_rule(1),
            row![side_bar, vertical_rule(1), main_content]
                .spacing(8)
                .padding(8)
        ])
        .width(Fill)
        .into()
    }

    pub fn theme(&self) -> Theme {
        if self.editor.theme().is_dark() {
            Theme::CatppuccinMocha
        } else {
            Theme::CatppuccinLatte
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
