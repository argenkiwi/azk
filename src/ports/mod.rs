//! Effect traits (ports). Nodes bound the graph environment `E` by the ports
//! they use and call through it, never touching stdout/stderr, stdin, clock,
//! disk, embeddings, or SQLite directly.

mod clock;
mod console;
mod embedder;
mod index;
mod note_store;
mod stdin;

pub use clock::Clock;
pub use console::Console;
pub use embedder::Embedder;
pub use index::Index;
pub use note_store::NoteStore;
pub use stdin::Stdin;
