use anda::Node;

use crate::nodes::guide;
use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum HelpPrintOutcome {
    Done,
}

/// Prints the resolved `help` guide as plain text. Terminal.
pub struct HelpPrintNode;

impl<E: Console> Node<State, E> for HelpPrintNode {
    type Outcome = HelpPrintOutcome;

    fn run(&mut self, state: State, env: &mut E) -> (State, HelpPrintOutcome) {
        if let Some(text) = guide(&state.topic) {
            env.write_line(text.trim_end());
        }
        (state, HelpPrintOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn print(topic: &str) -> Vec<String> {
        let mut env = ScriptedEnv::default();
        let state = State {
            topic: topic.into(),
            ..State::default()
        };
        let (_, outcome) = HelpPrintNode.run(state, &mut env);
        assert_eq!(outcome, HelpPrintOutcome::Done);
        env.printed
    }

    #[test]
    fn prints_the_guide_without_trailing_whitespace() {
        assert_eq!(print("get"), [guide("get").unwrap().trim_end()]);
    }

    #[test]
    fn prints_nothing_for_an_unknown_topic() {
        assert!(print("nope").is_empty());
    }
}
