use anda::Node;

use crate::state::State;

/// How many results `search` returns when the caller doesn't say.
pub const DEFAULT_LIMIT: usize = 5;

/// Where [`SearchInputNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum SearchInputOutcome {
    Given,
    /// No query; the usage message is queued.
    Missing,
}

/// Reads the `search` query and an optional result limit ([`DEFAULT_LIMIT`] when unspecified or
/// not a number) from the arguments.
pub struct SearchInputNode;

impl<E> Node<State, E> for SearchInputNode {
    type Outcome = SearchInputOutcome;

    fn run(&mut self, mut state: State, _: &mut E) -> (State, SearchInputOutcome) {
        let Some(query) = state.args.first().cloned() else {
            state.usage = Some(r#"Usage: azk search "<query>" [limit]"#.into());
            return (state, SearchInputOutcome::Missing);
        };
        let limit = state
            .args
            .get(1)
            .and_then(|l| l.parse().ok())
            .unwrap_or(DEFAULT_LIMIT);
        state.query = Some(query);
        state.limit = Some(limit);
        (state, SearchInputOutcome::Given)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(args: &[&str]) -> (SearchInputOutcome, State) {
        let (state, outcome) = SearchInputNode.run(State::new(args.iter().copied()), &mut ());
        (outcome, state)
    }

    #[test]
    fn reads_the_query_and_limit_when_given() {
        let (outcome, state) = input(&["cats", "3"]);

        assert_eq!(outcome, SearchInputOutcome::Given);
        assert_eq!(state.query.as_deref(), Some("cats"));
        assert_eq!(state.limit, Some(3));
    }

    #[test]
    fn defaults_the_limit_when_absent() {
        let (outcome, state) = input(&["cats"]);

        assert_eq!(outcome, SearchInputOutcome::Given);
        assert_eq!(state.limit, Some(DEFAULT_LIMIT));
    }

    #[test]
    fn defaults_the_limit_when_not_a_number() {
        let (outcome, state) = input(&["cats", "many"]);

        assert_eq!(outcome, SearchInputOutcome::Given);
        assert_eq!(state.limit, Some(DEFAULT_LIMIT));
    }

    #[test]
    fn queues_usage_when_the_query_is_missing() {
        let (outcome, state) = input(&[]);

        assert_eq!(outcome, SearchInputOutcome::Missing);
        assert_eq!(
            state.usage.as_deref(),
            Some(r#"Usage: azk search "<query>" [limit]"#)
        );
        assert_eq!(state.query, None);
    }
}
