use std::{path::PathBuf, sync::Arc};

use crate::Result;

#[derive(Debug, Clone)]
pub enum Message {
    OpenNote,
    NoteSelected(Option<PathBuf>),
    NoteLoaded(Result<(Arc<String>, PathBuf)>),
}
