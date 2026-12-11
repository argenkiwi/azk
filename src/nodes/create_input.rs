use anda::Node;
use serde_json::Value;

use crate::model::Link;
use crate::ports::Stdin;
use crate::state::State;

/// Where [`CreateInputNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum CreateInputOutcome {
    Valid,
    /// Malformed JSON, or no `title` or `body`; the usage message is queued.
    Invalid,
}

const INVALID_JSON: &str = r#"{"error":"invalid JSON on stdin"}"#;
const REQUIRED: &str = r#"{"error":"title and body are required"}"#;

fn strings(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// Reads `{ title, body, tags?, links? }` as JSON on stdin, for `create`.
pub struct CreateInputNode;

impl<E: Stdin> Node<State, E> for CreateInputNode {
    type Outcome = CreateInputOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, CreateInputOutcome) {
        let parsed = env
            .read_stdin()
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .filter(Value::is_object);
        let Some(json) = parsed else {
            state.usage = Some(INVALID_JSON.into());
            return (state, CreateInputOutcome::Invalid);
        };
        let (Some(title), Some(body)) = (json["title"].as_str(), json["body"].as_str()) else {
            state.usage = Some(REQUIRED.into());
            return (state, CreateInputOutcome::Invalid);
        };
        let links = match json.get("links") {
            None | Some(Value::Null) => Some(Vec::new()),
            Some(v) => serde_json::from_value::<Vec<Link>>(v.clone()).ok(),
        };
        let Some(links) = links else {
            state.usage = Some(INVALID_JSON.into());
            return (state, CreateInputOutcome::Invalid);
        };
        state.title = Some(title.to_string());
        state.body = Some(body.to_string());
        state.tags = Some(json.get("tags").and_then(strings).unwrap_or_default());
        state.links = links;
        (state, CreateInputOutcome::Valid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn input(stdin: Option<&str>) -> (CreateInputOutcome, State) {
        let mut env = ScriptedEnv {
            stdin: stdin.map(str::to_string),
            ..ScriptedEnv::default()
        };
        let (state, outcome) = CreateInputNode.run(State::default(), &mut env);
        (outcome, state)
    }

    #[test]
    fn reads_every_field_when_valid() {
        let (outcome, state) = input(Some(
            r#"{"title":"T","body":"B","tags":["x"],"links":[{"toId":"o","relation":"r"}]}"#,
        ));

        assert_eq!(outcome, CreateInputOutcome::Valid);
        assert_eq!(state.title.as_deref(), Some("T"));
        assert_eq!(state.body.as_deref(), Some("B"));
        assert_eq!(state.tags, Some(vec!["x".to_string()]));
        assert_eq!(
            state.links,
            [Link {
                to_id: "o".into(),
                relation: "r".into()
            }]
        );
        assert_eq!(state.usage, None);
    }

    #[test]
    fn defaults_tags_and_links_to_empty_when_absent() {
        let (outcome, state) = input(Some(r#"{"title":"T","body":"B","links":null}"#));

        assert_eq!(outcome, CreateInputOutcome::Valid);
        assert_eq!(state.tags, Some(Vec::new()));
        assert!(state.links.is_empty());
    }

    #[test]
    fn drops_tags_that_are_not_all_strings() {
        let (outcome, state) = input(Some(r#"{"title":"T","body":"B","tags":["x",1]}"#));

        assert_eq!(outcome, CreateInputOutcome::Valid);
        assert_eq!(state.tags, Some(Vec::new()));
    }

    #[test]
    fn queues_invalid_json_usage_when_stdin_is_unreadable() {
        let (outcome, state) = input(None);

        assert_eq!(outcome, CreateInputOutcome::Invalid);
        assert_eq!(state.usage.as_deref(), Some(INVALID_JSON));
    }

    #[test]
    fn queues_invalid_json_usage_when_malformed() {
        let (outcome, state) = input(Some("not json"));

        assert_eq!(outcome, CreateInputOutcome::Invalid);
        assert_eq!(state.usage.as_deref(), Some(INVALID_JSON));
    }

    #[test]
    fn queues_invalid_json_usage_when_not_an_object() {
        let (outcome, state) = input(Some(r#"["title","body"]"#));

        assert_eq!(outcome, CreateInputOutcome::Invalid);
        assert_eq!(state.usage.as_deref(), Some(INVALID_JSON));
    }

    #[test]
    fn queues_required_usage_when_body_is_missing() {
        let (outcome, state) = input(Some(r#"{"title":"T"}"#));

        assert_eq!(outcome, CreateInputOutcome::Invalid);
        assert_eq!(state.usage.as_deref(), Some(REQUIRED));
        assert_eq!(state.title, None);
    }

    #[test]
    fn queues_invalid_json_usage_when_links_are_malformed() {
        let (outcome, state) = input(Some(r#"{"title":"T","body":"B","links":[{"to":"o"}]}"#));

        assert_eq!(outcome, CreateInputOutcome::Invalid);
        assert_eq!(state.usage.as_deref(), Some(INVALID_JSON));
        assert_eq!(state.title, None);
    }
}
