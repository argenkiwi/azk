use anda::Node;

use crate::state::State;

/// Where [`ReindexNextNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum ReindexNextOutcome {
    Note,
    Done,
}

/// Takes the next note id off the `reindex` queue. The only node that decides how long the
/// reindex runs.
pub struct ReindexNextNode;

impl<E> Node<State, E> for ReindexNextNode {
    type Outcome = ReindexNextOutcome;

    fn run(&mut self, mut state: State, _: &mut E) -> (State, ReindexNextOutcome) {
        let next = state.take_next();
        let outcome = if next.is_some() {
            ReindexNextOutcome::Note
        } else {
            ReindexNextOutcome::Done
        };
        state.id = next;
        (state, outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_next_id_off_the_queue() {
        let state = State {
            remaining_ids: ["a".to_string(), "b".to_string()].into(),
            ..State::default()
        };

        let (state, outcome) = ReindexNextNode.run(state, &mut ());

        assert_eq!(outcome, ReindexNextOutcome::Note);
        assert_eq!(state.id.as_deref(), Some("a"));
        assert_eq!(state.remaining_ids, ["b"]);
    }

    #[test]
    fn is_done_and_clears_the_id_when_the_queue_is_empty() {
        let state = State {
            id: Some("last".into()),
            ..State::default()
        };

        let (state, outcome) = ReindexNextNode.run(state, &mut ());

        assert_eq!(outcome, ReindexNextOutcome::Done);
        assert_eq!(state.id, None);
    }
}
