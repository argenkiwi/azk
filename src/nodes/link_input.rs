use anda::Node;

use crate::state::State;

/// Where [`LinkInputNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum LinkInputOutcome {
    Given,
    /// Fewer than three arguments; the usage message is queued.
    Missing,
}

/// Reads the source id, target id and relation phrase for `link` from the arguments.
pub struct LinkInputNode;

impl<E> Node<State, E> for LinkInputNode {
    type Outcome = LinkInputOutcome;

    fn run(&mut self, mut state: State, _: &mut E) -> (State, LinkInputOutcome) {
        let [from, to, relation, ..] = state.args.as_slice() else {
            state.usage = Some(r#"Usage: azk link <fromId> <toId> "<relation>""#.into());
            return (state, LinkInputOutcome::Missing);
        };
        state.from_id = Some(from.clone());
        state.to_id = Some(to.clone());
        state.relation = Some(relation.clone());
        (state, LinkInputOutcome::Given)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(args: &[&str]) -> (LinkInputOutcome, State) {
        let (state, outcome) = LinkInputNode.run(State::new(args.iter().copied()), &mut ());
        (outcome, state)
    }

    #[test]
    fn reads_both_ends_and_the_relation_when_given() {
        let (outcome, state) = input(&["a", "b", "builds on"]);

        assert_eq!(outcome, LinkInputOutcome::Given);
        assert_eq!(state.from_id.as_deref(), Some("a"));
        assert_eq!(state.to_id.as_deref(), Some("b"));
        assert_eq!(state.relation.as_deref(), Some("builds on"));
        assert_eq!(state.usage, None);
    }

    #[test]
    fn queues_usage_when_an_argument_is_missing() {
        let (outcome, state) = input(&["a", "b"]);

        assert_eq!(outcome, LinkInputOutcome::Missing);
        assert_eq!(
            state.usage.as_deref(),
            Some(r#"Usage: azk link <fromId> <toId> "<relation>""#)
        );
        assert_eq!(state.from_id, None);
    }
}
