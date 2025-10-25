use iced::Font;
use notes::App;

fn main() -> iced::Result {
    iced::application("Jade", App::update, App::view)
        .theme(App::theme)
        .font(include_bytes!("../../font/jade-icons.ttf"))
        .font(include_bytes!("../../font/FiraCodeNerdFont-Regular.ttf"))
        .font(include_bytes!("../../font/FiraCodeNerdFont-Retina.ttf"))
        .font(include_bytes!("../../font/FiraCodeNerdFont-Medium.ttf"))
        .default_font(Font::DEFAULT)
        .run()
}
