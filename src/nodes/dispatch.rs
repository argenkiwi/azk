use anda::Node;

use crate::state::{State, Verb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum DispatchOutcome {
    Search,
    Create,
    Get,
    Update,
    Delete,
    Link,
    Reindex,
    Help,
}

/// Reads the verb from `args[0]` (case-insensitively), strips it from `args`,
/// and routes to that verb's entry node. Missing or unknown verbs route to
/// `Help` (with the unknown verb kept in `args` so `HelpInput` rejects it).
pub struct DispatchNode;

impl<E> Node<State, E> for DispatchNode {
    type Outcome = DispatchOutcome;

    fn run(&mut self, mut state: State, _: &mut E) -> (State, DispatchOutcome) {
        let Some((first, rest)) = state.args.split_first() else {
            state.verb = Verb::Help;
            return (state, DispatchOutcome::Help);
        };
        let (verb, outcome, args) = match first.to_lowercase().as_str() {
            "search" => (Verb::Search, DispatchOutcome::Search, rest.to_vec()),
            "create" => (Verb::Create, DispatchOutcome::Create, rest.to_vec()),
            "get" => (Verb::Get, DispatchOutcome::Get, rest.to_vec()),
            "update" => (Verb::Update, DispatchOutcome::Update, rest.to_vec()),
            "delete" => (Verb::Delete, DispatchOutcome::Delete, rest.to_vec()),
            "link" => (Verb::Link, DispatchOutcome::Link, rest.to_vec()),
            "reindex" => (Verb::Reindex, DispatchOutcome::Reindex, rest.to_vec()),
            "help" => (Verb::Help, DispatchOutcome::Help, rest.to_vec()),
            _ => (Verb::Help, DispatchOutcome::Help, vec![first.clone()]),
        };
        state.verb = verb;
        state.args = args;
        (state, outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dispatch(args: &[&str]) -> (State, DispatchOutcome) {
        DispatchNode.run(State::new(args.iter().copied()), &mut ())
    }

    #[test]
    fn empty_args_routes_to_help_with_no_args() {
        let (state, outcome) = dispatch(&[]);
        assert_eq!(outcome, DispatchOutcome::Help);
        assert_eq!(state.verb, Verb::Help);
        assert!(state.args.is_empty());
    }

    #[test]
    fn known_verbs_route_case_insensitively_and_strip_verb() {
        for (input, verb, expected) in [
            ("SEARCH", Verb::Search, DispatchOutcome::Search),
            ("create", Verb::Create, DispatchOutcome::Create),
            ("Get", Verb::Get, DispatchOutcome::Get),
            ("update", Verb::Update, DispatchOutcome::Update),
            ("delete", Verb::Delete, DispatchOutcome::Delete),
            ("link", Verb::Link, DispatchOutcome::Link),
            ("reindex", Verb::Reindex, DispatchOutcome::Reindex),
            ("help", Verb::Help, DispatchOutcome::Help),
        ] {
            let (state, outcome) = dispatch(&[input, "arg1", "arg2"]);
            assert_eq!(outcome, expected);
            assert_eq!(state.verb, verb);
            assert_eq!(state.args, ["arg1", "arg2"]);
        }
    }

    #[test]
    fn unknown_verb_routes_to_help_preserving_the_verb_for_usage() {
        let (state, outcome) = dispatch(&["frobnicate", "extra"]);
        assert_eq!(outcome, DispatchOutcome::Help);
        assert_eq!(state.verb, Verb::Help);
        assert_eq!(state.args, ["frobnicate"]);
    }
}
