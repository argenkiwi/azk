# Agent instructions

This is an [`anda`](https://github.com/argenkiwi/anda) project: a CLI built as a single typed graph of small, tested nodes in `src/graph.rs`.

## Layout

- **`src/main.rs`**: Thin entry point: builds `SystemEnv` and `State`, runs `azk_graph()`, and maps the exit to `exit_code()`.
- **`src/lib.rs`**: Declares the modules and re-exports `Id`, `azk_graph`, `exit_code`, `State` and `SystemEnv`.
- **`src/graph.rs`**: Declares `enum Id` (every node position), `fn node<E>(id: Id) -> Routed<State, E, Id>`, `azk_graph()`, `exit_code()`, and full-graph tests. `Dispatch` is the entry node.
- **`src/state.rs`**: Defines `Verb` and the shared `State` struct passed between nodes.
- **`src/model.rs`**: Defines domain structs (`Note`, `NoteLink`, `Link`, `GraphLink`, `Hit`) and `body_hash`.
- **`src/ports/`**: Narrow `&mut self` effect traits (`Console`, `Stdin`, `Clock`, `NoteStore`, `Embedder`, `Index`), one trait per file.
- **`src/env/`**: `SystemEnv` (production I/O in `system.rs`, delegating to `clock.rs`, `embed.rs`, `index.rs`, `notes.rs`) and `ScriptedEnv` (in-memory test double in `scripted.rs`). Only `src/env/` may perform I/O or depend on I/O crates directly.
- **`src/nodes/`**: One file per node, exporting `<Name>Node` and `<Name>Outcome` from `src/nodes/mod.rs`. Nodes implement `anda::Node<State, E>`, bounding `E` only by the ports they use (or `impl<E> Node<State, E>` for pure nodes).
- **`src/guides/`**: Help Markdown compiled into the binary and indexed in `GUIDES` in `src/nodes/mod.rs`.
- **`SPECS.md`**: Plain-language specification of the graph, usage, exit codes, nodes, and shared state. Update it in the same commit as graph or node changes.

## Conventions

- **Errors are outcomes**: `anda::Node::run` is synchronous and infallible. Operational failures print `{ "error": ... }` via `fail(env, &mut state, msg)` and return a failure `Outcome` routed to `Next::End`. Only `Id::Usage` exits `1`; all other terminal outcomes exit `0`.
- **Reusing nodes**: A node shared across multiple verbs (`EmbedNode`, `WriteNoteNode`, `IndexUpsertNode`, `ExistsCheckNode`, `CreateLinksNode`, `IdArgNode`, `UsageNode`) stays one struct and is bound at separate `Id` variants in `src/graph.rs`.
- **New verbs**: Add a `Verb` variant and `DispatchOutcome` variant, write the verb's nodes, wire them in `src/graph.rs`, add `src/guides/<verb>.md` and register it in `GUIDES` in `src/nodes/mod.rs`, list it in `src/guides/general.md` and `README.md`, and update `SPECS.md`.
- **Verify**: Finish with `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `cargo fmt --check`.
- **Running locally**: `cargo run -- <verb>` reads and writes `notes/` and `.azk/` in the current directory, which in this repo is azk's own Zettelkasten. Run it from a scratch directory unless you mean to change those notes.
