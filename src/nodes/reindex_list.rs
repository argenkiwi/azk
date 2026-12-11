use anda::Node;

use crate::nodes::fail;
use crate::ports::{Console, NoteStore};
use crate::state::State;

/// Where [`ReindexListNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum ReindexListOutcome {
    Listed,
    /// The notes directory could not be read; the error was printed.
    Failed,
}

/// Seeds the `reindex` loop from the Markdown files on disk and zeroes the counters.
///
/// Must stay the entry node of the reindex flow: the counters are accumulated onto downstream.
pub struct ReindexListNode;

impl<E: NoteStore + Console> Node<State, E> for ReindexListNode {
    type Outcome = ReindexListOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, ReindexListOutcome) {
        match env.list() {
            Ok(ids) => {
                state.seed_queue(ids);
                (state, ReindexListOutcome::Listed)
            }
            Err(e) => {
                fail(env, &mut state, format!("could not list notes: {e}"));
                (state, ReindexListOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};

    #[test]
    fn seeds_the_queue_and_zeroes_the_counters() {
        let mut env = ScriptedEnv::default()
            .with_note(note("a", "A", "x"))
            .with_note(note("b", "B", "y"));
        let state = State {
            indexed: 3,
            updated: 2,
            ..State::default()
        };

        let (state, outcome) = ReindexListNode.run(state, &mut env);

        assert_eq!(outcome, ReindexListOutcome::Listed);
        assert_eq!(state.all_ids, ["a", "b"]);
        assert_eq!(state.remaining_ids, ["a", "b"]);
        assert_eq!(state.queue_summary(), (0, 0, 0, 2));
    }

    #[test]
    fn fails_and_leaves_the_queue_alone_when_notes_cannot_be_listed() {
        let mut env = ScriptedEnv {
            fail_notes: true,
            ..ScriptedEnv::default()
        };

        let (state, outcome) = ReindexListNode.run(State::default(), &mut env);

        assert_eq!(outcome, ReindexListOutcome::Failed);
        assert_eq!(
            state.error.as_deref(),
            Some("could not list notes: disk is broken")
        );
        assert_eq!(
            env.printed_json()["error"],
            "could not list notes: disk is broken"
        );
        assert!(state.remaining_ids.is_empty());
    }
}
