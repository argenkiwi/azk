use anda::Node;

use crate::state::State;

/// Where [`IdArgNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum IdArgOutcome {
    /// An id was given and is now in the state.
    Given,
    /// No id; the usage message is queued.
    Missing,
}

/// Reads a note id from the first argument.
///
/// Shared by `get`, `update` and `delete`: the default usage line is built from the verb
/// `Dispatch` recorded, and a position with other needs (like `update`'s stdin) supplies its own.
#[derive(Clone, Debug, Default)]
pub struct IdArgNode {
    usage: Option<String>,
}

impl IdArgNode {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_usage(usage: impl Into<String>) -> Self {
        Self {
            usage: Some(usage.into()),
        }
    }
}

impl<E> Node<State, E> for IdArgNode {
    type Outcome = IdArgOutcome;

    fn run(&mut self, mut state: State, _: &mut E) -> (State, IdArgOutcome) {
        match state.args.first().cloned() {
            Some(id) => {
                state.id = Some(id);
                (state, IdArgOutcome::Given)
            }
            None => {
                let usage = self
                    .usage
                    .clone()
                    .unwrap_or_else(|| format!("Usage: azk {} <id>", state.verb.as_str()));
                state.usage = Some(usage);
                (state, IdArgOutcome::Missing)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Verb;

    fn id_arg(mut node: IdArgNode, args: &[&str]) -> (IdArgOutcome, State) {
        let state = State {
            args: args.iter().map(|a| (*a).to_string()).collect(),
            verb: Verb::Get,
            ..State::default()
        };
        let (state, outcome) = node.run(state, &mut ());
        (outcome, state)
    }

    #[test]
    fn reads_the_id_when_given() {
        let (outcome, state) = id_arg(IdArgNode::new(), &["a", "extra"]);

        assert_eq!(outcome, IdArgOutcome::Given);
        assert_eq!(state.id.as_deref(), Some("a"));
        assert_eq!(state.usage, None);
    }

    #[test]
    fn queues_usage_built_from_the_verb_when_missing() {
        let (outcome, state) = id_arg(IdArgNode::new(), &[]);

        assert_eq!(outcome, IdArgOutcome::Missing);
        assert_eq!(state.usage.as_deref(), Some("Usage: azk get <id>"));
        assert_eq!(state.id, None);
    }

    #[test]
    fn queues_the_supplied_usage_when_missing() {
        let (outcome, state) = id_arg(IdArgNode::with_usage("custom"), &[]);

        assert_eq!(outcome, IdArgOutcome::Missing);
        assert_eq!(state.usage.as_deref(), Some("custom"));
    }
}
