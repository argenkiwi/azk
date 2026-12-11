use anda::Node;

use crate::nodes::fail;
use crate::ports::{Console, Index};
use crate::state::State;

/// Where [`IndexUpsertNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum IndexUpsertOutcome {
    Indexed,
    /// The index rejected the note; the error was printed.
    Failed,
}

/// Upserts the note into the index, hashing its body so a later reindex can tell it changed.
///
/// Shared by `create`, `update` and `reindex`. No embedding leaves any stored vector alone.
pub struct IndexUpsertNode;

impl<E: Index + Console> Node<State, E> for IndexUpsertNode {
    type Outcome = IndexUpsertOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, IndexUpsertOutcome) {
        let Some(note) = state.note.clone() else {
            fail(env, &mut state, "no note to index".into());
            return (state, IndexUpsertOutcome::Failed);
        };
        match env.upsert(&note, state.embedding.as_deref()) {
            Ok(()) => (state, IndexUpsertOutcome::Indexed),
            Err(e) => {
                fail(env, &mut state, e);
                (state, IndexUpsertOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};
    use crate::model::{Note, body_hash};

    fn upsert(
        env: &mut ScriptedEnv,
        note: Option<Note>,
        embedding: Option<Vec<f32>>,
    ) -> (IndexUpsertOutcome, State) {
        let state = State {
            note,
            embedding,
            ..State::default()
        };
        let (state, outcome) = IndexUpsertNode.run(state, env);
        (outcome, state)
    }

    #[test]
    fn indexes_the_note_with_its_hash_and_vector() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = upsert(&mut env, Some(note("a", "A", "body")), Some(vec![1.0]));

        assert_eq!(outcome, IndexUpsertOutcome::Indexed);
        assert_eq!(state.error, None);
        assert_eq!(env.indexed_hash("a").unwrap(), Some(body_hash("body")));
        assert_eq!(env.stored_vector("a"), Some([1.0].as_slice()));
    }

    #[test]
    fn keeps_the_stored_vector_without_an_embedding() {
        let mut env = ScriptedEnv::default();
        env.upsert(&note("a", "A", "old"), Some(&[2.0])).unwrap();

        let (outcome, _) = upsert(&mut env, Some(note("a", "A2", "old")), None);

        assert_eq!(outcome, IndexUpsertOutcome::Indexed);
        assert_eq!(env.stored_vector("a"), Some([2.0].as_slice()));
    }

    #[test]
    fn prints_an_error_without_a_note() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = upsert(&mut env, None, None);

        assert_eq!(outcome, IndexUpsertOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("no note to index"));
        assert_eq!(env.printed_json()["error"], "no note to index");
    }

    #[test]
    fn prints_an_error_when_the_index_rejects_the_note() {
        let mut env = ScriptedEnv {
            fail_index: true,
            ..ScriptedEnv::default()
        };

        let (outcome, state) = upsert(&mut env, Some(note("a", "A", "body")), None);

        assert_eq!(outcome, IndexUpsertOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is broken"));
        assert_eq!(env.printed_json()["error"], "index is broken");
    }
}
