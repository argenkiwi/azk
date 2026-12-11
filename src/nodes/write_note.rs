use anda::Node;

use crate::nodes::fail;
use crate::ports::{Console, NoteStore};
use crate::state::State;

/// Where [`WriteNoteNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum WriteNoteOutcome {
    Written,
    /// The write failed; the error was printed.
    Failed,
}

/// Persists the note to its Markdown file — the source of truth, written before the index.
///
/// Shared by `create`, `update` and `link`.
pub struct WriteNoteNode;

impl<E: NoteStore + Console> Node<State, E> for WriteNoteNode {
    type Outcome = WriteNoteOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, WriteNoteOutcome) {
        let Some(note) = state.note.clone() else {
            fail(env, &mut state, "no note to write".into());
            return (state, WriteNoteOutcome::Failed);
        };
        match env.write(&note) {
            Ok(()) => (state, WriteNoteOutcome::Written),
            Err(e) => {
                fail(
                    env,
                    &mut state,
                    format!("could not write note {}: {e}", note.id),
                );
                (state, WriteNoteOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};
    use crate::model::Note;

    fn write(env: &mut ScriptedEnv, note: Option<Note>) -> (WriteNoteOutcome, State) {
        let state = State {
            note,
            ..State::default()
        };
        let (state, outcome) = WriteNoteNode.run(state, env);
        (outcome, state)
    }

    #[test]
    fn writes_the_note_file() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = write(&mut env, Some(note("a", "A", "body")));

        assert_eq!(outcome, WriteNoteOutcome::Written);
        assert_eq!(state.error, None);
        assert_eq!(env.file("a"), Some(&note("a", "A", "body")));
        assert!(env.printed().is_empty());
    }

    #[test]
    fn prints_an_error_without_a_note() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = write(&mut env, None);

        assert_eq!(outcome, WriteNoteOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("no note to write"));
        assert_eq!(env.printed_json()["error"], "no note to write");
    }

    #[test]
    fn prints_an_error_when_the_write_fails() {
        let mut env = ScriptedEnv {
            fail_notes: true,
            ..ScriptedEnv::default()
        };

        let (outcome, state) = write(&mut env, Some(note("a", "A", "body")));

        assert_eq!(outcome, WriteNoteOutcome::Failed);
        assert_eq!(
            state.error.as_deref(),
            Some("could not write note a: disk is broken")
        );
        assert_eq!(env.file("a"), None);
    }
}
