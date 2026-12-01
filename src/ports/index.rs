use crate::model::{GraphLink, Hit, Link, Note};

/// The derived SQLite index. Errors are the message to show the caller.
pub trait Index {
    /// Upserts a note, hashing its body. `None` leaves any stored vector alone.
    fn upsert(&mut self, note: &Note, embedding: Option<&[f32]>) -> Result<(), String>;
    /// The body hash the index holds for `id`, if it is indexed.
    fn indexed_hash(&mut self, id: &str) -> Result<Option<String>, String>;
    /// Adds links out of `from`, ignoring ones already there.
    fn add_links(&mut self, from: &str, links: &[Link]) -> Result<(), String>;
    /// Replaces every link out of `from`.
    fn replace_links(&mut self, from: &str, links: &[Link]) -> Result<(), String>;
    /// Every link touching `id`, in either direction.
    fn links_for(&mut self, id: &str) -> Result<Vec<GraphLink>, String>;
    /// Removes the entry for `id` and every link touching it.
    fn delete(&mut self, id: &str) -> Result<(), String>;
    /// Full-text matches, best first.
    fn keyword_search(&mut self, query: &str, limit: usize) -> Result<Vec<Hit>, String>;
    /// The notes closest to `vector`, best first.
    fn semantic_search(&mut self, vector: &[f32], limit: usize) -> Result<Vec<Hit>, String>;
    /// Drops entries whose id is not in `keep`, returning how many went.
    fn prune(&mut self, keep: &[String]) -> Result<usize, String>;
}
