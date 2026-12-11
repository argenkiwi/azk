use anda::Node;

use crate::model::body_hash;
use crate::nodes::fail;
use crate::ports::{Console, Index, NoteStore};
use crate::state::State;

/// Where [`DetectChangeNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum DetectChangeOutcome {
    Read,
    /// The file vanished between listing and reading.
    Vanished,
    /// The note or index could not be read; the error was printed.
    Failed,
}

/// Reads the current `reindex` note and decides whether it needs re-embedding, by comparing its
/// body hash with the index's, counting it as newly indexed or updated.
///
/// The pending embed text is cleared when nothing changed, so one note's body can never be
/// carried into the next one's embedding.
pub struct DetectChangeNode;

impl<E: NoteStore + Index + Console> Node<State, E> for DetectChangeNode {
    type Outcome = DetectChangeOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, DetectChangeOutcome) {
        let id = state.id.clone().unwrap_or_default();
        let note = match env.read(&id) {
            Ok(Some(note)) => note,
            Ok(None) => {
                state.note = None;
                state.text_to_embed = None;
                return (state, DetectChangeOutcome::Vanished);
            }
            Err(e) => {
                fail(env, &mut state, format!("could not read note {id}: {e}"));
                return (state, DetectChangeOutcome::Failed);
            }
        };
        let stored = match env.indexed_hash(&id) {
            Ok(stored) => stored,
            Err(e) => {
                fail(env, &mut state, e);
                return (state, DetectChangeOutcome::Failed);
            }
        };
        let changed = match stored {
            None => {
                state.indexed += 1;
                true
            }
            Some(hash) if hash != body_hash(&note.body) => {
                state.updated += 1;
                true
            }
            Some(_) => false,
        };
        state.text_to_embed = changed.then(|| note.body.clone());
        state.note = Some(note);
        (state, DetectChangeOutcome::Read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};

    fn stale_state() -> State {
        State {
            id: Some("a".into()),
            note: Some(note("old", "Old", "old")),
            text_to_embed: Some("old".into()),
            ..State::default()
        }
    }

    fn detect(env: &mut ScriptedEnv) -> (DetectChangeOutcome, State) {
        let (state, outcome) = DetectChangeNode.run(stale_state(), env);
        (outcome, state)
    }

    #[test]
    fn counts_a_new_note_as_indexed_and_queues_its_body() {
        let mut env = ScriptedEnv::default().with_note(note("a", "A", "body"));

        let (outcome, state) = detect(&mut env);

        assert_eq!(outcome, DetectChangeOutcome::Read);
        assert_eq!((state.indexed, state.updated), (1, 0));
        assert_eq!(state.text_to_embed.as_deref(), Some("body"));
        assert_eq!(state.note.unwrap().id, "a");
    }

    #[test]
    fn counts_a_changed_body_as_updated_and_queues_it() {
        let mut env = ScriptedEnv::default();
        env.upsert(&note("a", "A", "before"), None).unwrap();
        env.write_for_test(note("a", "A", "after"));

        let (outcome, state) = detect(&mut env);

        assert_eq!(outcome, DetectChangeOutcome::Read);
        assert_eq!((state.indexed, state.updated), (0, 1));
        assert_eq!(state.text_to_embed.as_deref(), Some("after"));
    }

    #[test]
    fn clears_the_embed_text_when_the_body_is_unchanged() {
        let mut env = ScriptedEnv::default().with_note(note("a", "A", "same"));
        env.upsert(&note("a", "A", "same"), None).unwrap();

        let (outcome, state) = detect(&mut env);

        assert_eq!(outcome, DetectChangeOutcome::Read);
        assert_eq!((state.indexed, state.updated), (0, 0));
        assert_eq!(state.text_to_embed, None);
        assert_eq!(state.note.unwrap().id, "a");
    }

    #[test]
    fn clears_the_note_and_embed_text_when_the_file_vanished() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = detect(&mut env);

        assert_eq!(outcome, DetectChangeOutcome::Vanished);
        assert_eq!(state.note, None);
        assert_eq!(state.text_to_embed, None);
    }

    #[test]
    fn fails_and_leaves_the_state_alone_when_the_note_cannot_be_read() {
        let mut env = ScriptedEnv {
            fail_notes: true,
            ..ScriptedEnv::default()
        };

        let (outcome, state) = detect(&mut env);

        assert_eq!(outcome, DetectChangeOutcome::Failed);
        assert_eq!(
            state.error.as_deref(),
            Some("could not read note a: disk is broken")
        );
        assert_eq!(
            env.printed_json()["error"],
            "could not read note a: disk is broken"
        );
        assert_eq!(state.note.unwrap().id, "old");
        assert_eq!(state.text_to_embed.as_deref(), Some("old"));
    }

    #[test]
    fn fails_and_counts_nothing_when_the_index_cannot_be_read() {
        let mut env = ScriptedEnv {
            fail_index_reads: true,
            ..ScriptedEnv::default()
        }
        .with_note(note("a", "A", "body"));

        let (outcome, state) = detect(&mut env);

        assert_eq!(outcome, DetectChangeOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is unreadable"));
        assert_eq!(env.printed_json()["error"], "index is unreadable");
        assert_eq!((state.indexed, state.updated), (0, 0));
        assert_eq!(state.note.unwrap().id, "old");
    }
}
