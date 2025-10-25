use std::{path::PathBuf, sync::Arc};

use rfd::{AsyncFileDialog, FileHandle};
use tokio::fs;

use crate::Result;

pub async fn open_file() -> Option<PathBuf> {
    AsyncFileDialog::new()
        .set_title("Pick a note")
        .pick_file()
        .await
        .map(|fh: FileHandle| fh.path().to_path_buf())
}

pub async fn load_file<P: Into<PathBuf>>(path: P) -> Result<(Arc<String>, PathBuf)> {
    let path: PathBuf = path.into();

    let contents: Arc<String> = fs::read_to_string(&path).await.map(Arc::new)?;

    Ok((contents, path))
}
