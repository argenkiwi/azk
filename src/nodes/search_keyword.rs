use anda::Node;

use crate::nodes::{by_position, fail};
use crate::ports::{Console, Index};
use crate::state::State;

/// Where [`SearchKeywordNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum SearchKeywordOutcome {
    Done,
    /// The index could not be read; the error was printed.
    Failed,
}

/// Runs the `search` full-text query and queues the query for embedding.
///
/// An empty result is not a dead end: semantic search can still surface notes sharing no keywords.
pub struct SearchKeywordNode;

impl<E: Index + Console> Node<State, E> for SearchKeywordNode {
    type Outcome = SearchKeywordOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, SearchKeywordOutcome) {
        match env.keyword_search(state.query(), state.limit()) {
            Ok(hits) => {
                state.keyword_results = by_position(hits);
                state.text_to_embed = Some(state.query().to_string());
                (state, SearchKeywordOutcome::Done)
            }
            Err(e) => {
                fail(env, &mut state, e);
                (state, SearchKeywordOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, hit};

    fn keyword(env: &mut ScriptedEnv) -> (SearchKeywordOutcome, State) {
        let state = State {
            query: Some("cats".into()),
            ..State::default()
        };
        let (state, outcome) = SearchKeywordNode.run(state, env);
        (outcome, state)
    }

    #[test]
    fn scores_hits_by_position_and_queues_the_query() {
        let mut env = ScriptedEnv {
            keyword_hits: vec![hit("a", 9.0), hit("b", 9.0)],
            ..ScriptedEnv::default()
        };

        let (outcome, state) = keyword(&mut env);

        assert_eq!(outcome, SearchKeywordOutcome::Done);
        let scored: Vec<_> = state
            .keyword_results
            .iter()
            .map(|h| (h.id.as_str(), h.score))
            .collect();
        assert_eq!(scored, [("a", 1.0 / 61.0), ("b", 1.0 / 62.0)]);
        assert_eq!(state.text_to_embed.as_deref(), Some("cats"));
    }

    #[test]
    fn still_queues_the_query_when_nothing_matches() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = keyword(&mut env);

        assert_eq!(outcome, SearchKeywordOutcome::Done);
        assert!(state.keyword_results.is_empty());
        assert_eq!(state.text_to_embed.as_deref(), Some("cats"));
    }

    #[test]
    fn fails_and_queues_nothing_when_the_index_cannot_be_read() {
        let mut env = ScriptedEnv {
            fail_index_reads: true,
            ..ScriptedEnv::default()
        };

        let (outcome, state) = keyword(&mut env);

        assert_eq!(outcome, SearchKeywordOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is unreadable"));
        assert_eq!(env.printed_json()["error"], "index is unreadable");
        assert_eq!(state.text_to_embed, None);
    }
}
