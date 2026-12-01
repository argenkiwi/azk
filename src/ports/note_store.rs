use std::io;

use crate::model::Note;

/// The Markdown notes on disk, the source of truth.
pub trait NoteStore {
    /// `None` when there is no such note.
    fn read(&mut self, id: &str) -> io::Result<Option<Note>>;
    fn write(&mut self, note: &Note) -> io::Result<()>;
    fn list(&mut self) -> io::Result<Vec<String>>;
    fn remove(&mut self, id: &str) -> io::Result<()>;
}
