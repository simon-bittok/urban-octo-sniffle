use std::path::PathBuf;

pub fn load_fonts() -> PathBuf {
    let current_dir = std::env::current_dir().unwrap();
    let fonts_dir = current_dir.join("fonts");

    let fonts_name = "jade-icons.ttf";

    fonts_dir.join(fonts_name)
}
