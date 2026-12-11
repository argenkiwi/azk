use anda::Node;

use crate::nodes::{by_position, fail};
use crate::ports::{Console, Index};
use crate::state::State;

/// Where [`SearchSemanticNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum SearchSemanticOutcome {
    Done,
    /// The index could not be read; the error was printed.
    Failed,
}

/// Scores every indexed note against the `search` query vector, keeping the closest few.
///
/// Contributes nothing when the query could not be embedded, degrading to keyword-only.
pub struct SearchSemanticNode;

impl<E: Index + Console> Node<State, E> for SearchSemanticNode {
    type Outcome = SearchSemanticOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, SearchSemanticOutcome) {
        let hits = match state.embedding.as_deref() {
            Some(vector) => match env.semantic_search(vector, state.limit()) {
                Ok(hits) => hits,
                Err(e) => {
                    fail(env, &mut state, e);
                    return (state, SearchSemanticOutcome::Failed);
                }
            },
            None => Vec::new(),
        };
        state.semantic_results = by_position(hits);
        (state, SearchSemanticOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, hit};

    fn hits() -> ScriptedEnv {
        ScriptedEnv {
            semantic_hits: vec![hit("a", 0.9), hit("b", 0.8)],
            ..ScriptedEnv::default()
        }
    }

    fn semantic(
        env: &mut ScriptedEnv,
        embedding: Option<Vec<f32>>,
    ) -> (SearchSemanticOutcome, State) {
        let state = State {
            embedding,
            ..State::default()
        };
        let (state, outcome) = SearchSemanticNode.run(state, env);
        (outcome, state)
    }

    #[test]
    fn scores_hits_by_position_when_the_query_was_embedded() {
        let mut env = hits();

        let (outcome, state) = semantic(&mut env, Some(vec![1.0]));

        assert_eq!(outcome, SearchSemanticOutcome::Done);
        let scored: Vec<_> = state
            .semantic_results
            .iter()
            .map(|h| (h.id.as_str(), h.score))
            .collect();
        assert_eq!(scored, [("a", 1.0 / 61.0), ("b", 1.0 / 62.0)]);
    }

    #[test]
    fn contributes_nothing_without_a_query_vector() {
        let mut env = hits();

        let (outcome, state) = semantic(&mut env, None);

        assert_eq!(outcome, SearchSemanticOutcome::Done);
        assert!(state.semantic_results.is_empty());
    }

    #[test]
    fn fails_when_the_index_cannot_be_read() {
        let mut env = ScriptedEnv {
            fail_index_reads: true,
            ..hits()
        };

        let (outcome, state) = semantic(&mut env, Some(vec![1.0]));

        assert_eq!(outcome, SearchSemanticOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is unreadable"));
        assert_eq!(env.printed_json()["error"], "index is unreadable");
        assert!(state.semantic_results.is_empty());
    }
}
