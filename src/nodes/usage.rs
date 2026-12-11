use anda::Node;

use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum UsageOutcome {
    Usage,
}

/// Prints the pending usage message to stderr. Terminal: the process then exits 1.
pub struct UsageNode;

impl<E: Console> Node<State, E> for UsageNode {
    type Outcome = UsageOutcome;

    fn run(&mut self, state: State, console: &mut E) -> (State, UsageOutcome) {
        if let Some(message) = &state.usage {
            console.error_line(message);
        }
        (state, UsageOutcome::Usage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    #[test]
    fn prints_the_pending_message_to_stderr() {
        let mut env = ScriptedEnv::default();
        let state = State {
            usage: Some("Usage: azk get <id>".into()),
            ..State::default()
        };

        let (state, outcome) = UsageNode.run(state, &mut env);

        assert_eq!(outcome, UsageOutcome::Usage);
        assert_eq!(env.eprinted(), ["Usage: azk get <id>"]);
        assert!(env.printed().is_empty());
        assert!(state.usage.is_some());
    }

    #[test]
    fn prints_nothing_without_a_message() {
        let mut env = ScriptedEnv::default();

        let (_, outcome) = UsageNode.run(State::default(), &mut env);

        assert_eq!(outcome, UsageOutcome::Usage);
        assert!(env.eprinted().is_empty());
    }
}
