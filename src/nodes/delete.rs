use anda::Node;
use serde_json::json;

use crate::nodes::{fail, print_json};
use crate::ports::{Console, Index, NoteStore};
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum DeleteOutcome {
    Done,
    Failed,
}

/// Removes the note's file, its index entry, and every link touching it, then confirms. Terminal.
///
/// Works from the id alone: the existence check upstream has ruled out a missing note.
pub struct DeleteNode;

impl<E: Index + NoteStore + Console> Node<State, E> for DeleteNode {
    type Outcome = DeleteOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, DeleteOutcome) {
        let id = state.id.clone().unwrap_or_default();
        let removed = env
            .remove(&id)
            .map_err(|e| format!("could not remove note {id}: {e}"))
            .and_then(|()| env.delete(&id));
        match removed {
            Ok(()) => {
                print_json(env, &json!({ "id": id, "deleted": true }));
                (state, DeleteOutcome::Done)
            }
            Err(e) => {
                fail(env, &mut state, e);
                (state, DeleteOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};
    use crate::model::Link;

    fn indexed_note() -> ScriptedEnv {
        let mut env = ScriptedEnv::default()
            .with_note(note("a", "A", "x"))
            .with_note(note("b", "B", "y"));
        env.upsert(&note("a", "A", "x"), None).unwrap();
        let link = Link {
            to_id: "a".into(),
            relation: "r".into(),
        };
        env.add_links("b", &[link]).unwrap();
        env
    }

    fn delete(env: &mut ScriptedEnv) -> (DeleteOutcome, State) {
        let state = State {
            id: Some("a".into()),
            ..State::default()
        };
        let (state, outcome) = DeleteNode.run(state, env);
        (outcome, state)
    }

    #[test]
    fn removes_file_entry_and_links_then_confirms() {
        let mut env = indexed_note();

        let (outcome, state) = delete(&mut env);

        assert_eq!(outcome, DeleteOutcome::Done);
        assert_eq!(state.error, None);
        assert_eq!(env.file("a"), None);
        assert!(env.file("b").is_some());
        assert!(!env.indexed.contains_key("a"));
        assert!(env.links.is_empty());
        assert_eq!(env.printed_json(), json!({"id":"a","deleted":true}));
    }

    #[test]
    fn prints_an_error_and_keeps_the_index_when_the_file_cannot_be_removed() {
        let mut env = ScriptedEnv {
            fail_notes: true,
            ..indexed_note()
        };

        let (outcome, state) = delete(&mut env);

        assert_eq!(outcome, DeleteOutcome::Failed);
        assert_eq!(
            state.error.as_deref(),
            Some("could not remove note a: disk is broken")
        );
        assert_eq!(
            env.printed_json()["error"],
            "could not remove note a: disk is broken"
        );
        assert!(env.indexed.contains_key("a"));
    }

    #[test]
    fn prints_an_error_when_the_index_rejects_the_delete() {
        let mut env = ScriptedEnv {
            fail_index: true,
            ..indexed_note()
        };

        let (outcome, state) = delete(&mut env);

        assert_eq!(outcome, DeleteOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is broken"));
        assert_eq!(env.printed_json()["error"], "index is broken");
        assert_eq!(env.file("a"), None, "the file goes first");
    }
}
