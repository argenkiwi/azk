//! The `azk` Zettelkasten CLI as a library: the graph lives in [`graph`], the
//! entry point in `main.rs`. See `SPECS.md`.

mod env;
mod graph;
mod model;
mod nodes;
pub mod ports;
mod state;

pub use env::SystemEnv;
pub use graph::{Id, azk_graph, exit_code};
pub use state::State;
