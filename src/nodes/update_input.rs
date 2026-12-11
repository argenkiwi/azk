use anda::Node;
use serde::Deserialize;

use crate::ports::Stdin;
use crate::state::State;

/// Where [`UpdateInputNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum UpdateInputOutcome {
    Parsed,
    /// Malformed JSON; the usage message is queued.
    Invalid,
}

#[derive(Deserialize)]
struct Patch {
    title: Option<String>,
    body: Option<String>,
    tags: Option<Vec<String>>,
}

const INVALID_JSON: &str = r#"{"error":"invalid JSON on stdin"}"#;

/// Reads a partial `{ title?, body?, tags? }` for `update` as JSON on stdin. `{}` is a valid
/// no-op.
pub struct UpdateInputNode;

impl<E: Stdin> Node<State, E> for UpdateInputNode {
    type Outcome = UpdateInputOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, UpdateInputOutcome) {
        let patch = env
            .read_stdin()
            .ok()
            .and_then(|text| serde_json::from_str::<Patch>(&text).ok());
        let Some(patch) = patch else {
            state.usage = Some(INVALID_JSON.into());
            return (state, UpdateInputOutcome::Invalid);
        };
        state.title = patch.title;
        state.body = patch.body;
        state.tags = patch.tags;
        (state, UpdateInputOutcome::Parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn input(stdin: Option<&str>) -> (UpdateInputOutcome, State) {
        let mut env = ScriptedEnv {
            stdin: stdin.map(str::to_string),
            ..ScriptedEnv::default()
        };
        let (state, outcome) = UpdateInputNode.run(State::default(), &mut env);
        (outcome, state)
    }

    #[test]
    fn reads_the_supplied_fields() {
        let (outcome, state) = input(Some(r#"{"title":"T","body":"B","tags":["x"]}"#));

        assert_eq!(outcome, UpdateInputOutcome::Parsed);
        assert_eq!(state.title.as_deref(), Some("T"));
        assert_eq!(state.body.as_deref(), Some("B"));
        assert_eq!(state.tags, Some(vec!["x".to_string()]));
    }

    #[test]
    fn leaves_every_field_absent_for_an_empty_patch() {
        let (outcome, state) = input(Some("{}"));

        assert_eq!(outcome, UpdateInputOutcome::Parsed);
        assert_eq!((state.title, state.body, state.tags), (None, None, None));
        assert_eq!(state.usage, None);
    }

    #[test]
    fn queues_usage_when_malformed() {
        let (outcome, state) = input(Some(r#"{"tags":"x"}"#));

        assert_eq!(outcome, UpdateInputOutcome::Invalid);
        assert_eq!(state.usage.as_deref(), Some(INVALID_JSON));
    }

    #[test]
    fn queues_usage_when_stdin_is_unreadable() {
        let (outcome, state) = input(None);

        assert_eq!(outcome, UpdateInputOutcome::Invalid);
        assert_eq!(state.usage.as_deref(), Some(INVALID_JSON));
    }
}
