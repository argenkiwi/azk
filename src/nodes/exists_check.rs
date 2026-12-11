use anda::Node;

use crate::nodes::fail;
use crate::ports::{Console, NoteStore};
use crate::state::State;

/// Where [`ExistsCheckNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum ExistsCheckOutcome {
    /// The note was read and is now in the state.
    Found,
    /// No such note (or it could not be read); the error was printed.
    Missing,
}

/// Reads the note by id and attaches it, so downstream nodes don't read it again.
///
/// Shared by `get`, `update` and `delete`.
pub struct ExistsCheckNode;

impl<E: NoteStore + Console> Node<State, E> for ExistsCheckNode {
    type Outcome = ExistsCheckOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, ExistsCheckOutcome) {
        let id = state.id.clone().unwrap_or_default();
        match env.read(&id) {
            Ok(Some(note)) => {
                state.note = Some(note);
                (state, ExistsCheckOutcome::Found)
            }
            Ok(None) => {
                fail(env, &mut state, format!("note {id} not found"));
                (state, ExistsCheckOutcome::Missing)
            }
            Err(e) => {
                fail(env, &mut state, format!("could not read note {id}: {e}"));
                (state, ExistsCheckOutcome::Missing)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};

    fn check(env: &mut ScriptedEnv, id: &str) -> (ExistsCheckOutcome, State) {
        let state = State {
            id: Some(id.into()),
            ..State::default()
        };
        let (state, outcome) = ExistsCheckNode.run(state, env);
        (outcome, state)
    }

    #[test]
    fn attaches_the_note_when_found() {
        let mut env = ScriptedEnv::default().with_note(note("a", "A", "body"));

        let (outcome, state) = check(&mut env, "a");

        assert_eq!(outcome, ExistsCheckOutcome::Found);
        assert_eq!(state.note.map(|n| n.title).as_deref(), Some("A"));
        assert!(env.printed().is_empty());
    }

    #[test]
    fn prints_an_error_when_missing() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = check(&mut env, "nope");

        assert_eq!(outcome, ExistsCheckOutcome::Missing);
        assert_eq!(state.error.as_deref(), Some("note nope not found"));
        assert_eq!(env.printed_json()["error"], "note nope not found");
    }
}
