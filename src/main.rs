//! Entry point: builds the environment and runs the graph.

use std::process::ExitCode;

use azk::{State, SystemEnv, azk_graph, exit_code};

fn main() -> ExitCode {
    let mut env = SystemEnv;
    let state = State::new(std::env::args().skip(1));
    let exit = azk_graph().run(state, &mut env);
    exit_code(&exit)
}
