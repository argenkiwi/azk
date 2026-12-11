use anda::Node;

use crate::nodes::{guide, verbs};
use crate::state::State;

/// Where [`HelpInputNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum HelpInputOutcome {
    Known,
    /// A verb azk doesn't have; the usage message is queued.
    Unknown,
}

/// Reads the optional verb for `help` from the first argument, case-insensitively.
pub struct HelpInputNode;

impl<E> Node<State, E> for HelpInputNode {
    type Outcome = HelpInputOutcome;

    fn run(&mut self, mut state: State, _: &mut E) -> (State, HelpInputOutcome) {
        let topic = state
            .args
            .first()
            .map_or_else(|| "general".to_string(), |verb| verb.to_lowercase());
        if guide(&topic).is_some() {
            state.topic = topic;
            (state, HelpInputOutcome::Known)
        } else {
            state.usage = Some(format!("Usage: azk help [{}]", verbs().join("|")));
            (state, HelpInputOutcome::Unknown)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(args: &[&str]) -> (HelpInputOutcome, State) {
        let (state, outcome) = HelpInputNode.run(State::new(args.iter().copied()), &mut ());
        (outcome, state)
    }

    #[test]
    fn picks_general_when_no_verb_is_given() {
        let (outcome, state) = input(&[]);

        assert_eq!(outcome, HelpInputOutcome::Known);
        assert_eq!(state.topic, "general");
    }

    #[test]
    fn picks_a_known_verb_case_insensitively() {
        let (outcome, state) = input(&["SEARCH"]);

        assert_eq!(outcome, HelpInputOutcome::Known);
        assert_eq!(state.topic, "search");
        assert_eq!(state.usage, None);
    }

    #[test]
    fn queues_usage_listing_the_verbs_when_unknown() {
        let (outcome, state) = input(&["frobnicate"]);

        assert_eq!(outcome, HelpInputOutcome::Unknown);
        assert_eq!(
            state.usage.as_deref(),
            Some("Usage: azk help [search|create|get|update|delete|link|reindex|help]")
        );
        assert_eq!(state.topic, "");
    }
}
