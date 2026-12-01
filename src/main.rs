//! The `azk` command line: a Zettelkasten CLI built as an `anda` graph. See `spec.md`.

mod env;
mod model;
mod nodes;
mod ports;
mod state;

use std::process::ExitCode;

use anda::{Exit, Graph, Next, Routed};

use env::SystemEnv;
use nodes::{
    CreateFinishNode, CreateFinishOutcome, CreateInitNode, CreateInitOutcome, CreateInputNode,
    CreateInputOutcome, CreateLinksNode, CreateLinksOutcome, DeleteNode, DeleteOutcome,
    DetectChangeNode, DetectChangeOutcome, DispatchNode, DispatchOutcome, EmbedNode, EmbedOutcome,
    ExistsCheckNode, ExistsCheckOutcome, GetNode, GetOutcome, HelpInputNode, HelpInputOutcome,
    HelpPrintNode, HelpPrintOutcome, IdArgNode, IdArgOutcome, IndexUpsertNode, IndexUpsertOutcome,
    LinkFinishNode, LinkFinishOutcome, LinkInputNode, LinkInputOutcome, LinkValidateNode,
    LinkValidateOutcome, MergeRankNode, MergeRankOutcome, PruneOrphansNode, PruneOrphansOutcome,
    ReindexFinishNode, ReindexFinishOutcome, ReindexListNode, ReindexListOutcome, ReindexNextNode,
    ReindexNextOutcome, ReplaceLinksNode, ReplaceLinksOutcome, SearchInputNode, SearchInputOutcome,
    SearchKeywordNode, SearchKeywordOutcome, SearchSemanticNode, SearchSemanticOutcome,
    UpdateFinishNode, UpdateFinishOutcome, UpdateInputNode, UpdateInputOutcome, UpdateMergeNode,
    UpdateMergeOutcome, UsageNode, UsageOutcome, WriteNoteNode, WriteNoteOutcome,
};
use ports::{Clock, Console, Embedder, Index, NoteStore, Stdin};
use state::State;

/// Graph node positions across all 8 verbs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Id {
    Dispatch,
    Usage,
    // search
    SearchInput,
    SearchKeyword,
    SearchEmbed,
    SearchSemantic,
    MergeRank,
    // create
    CreateInput,
    CreateInit,
    CreateEmbed,
    CreateWriteNote,
    CreateIndexUpsert,
    CreateLinks,
    CreateFinish,
    // get
    GetIdArg,
    GetExistsCheck,
    Get,
    // update
    UpdateIdArg,
    UpdateInput,
    UpdateExistsCheck,
    UpdateMerge,
    UpdateEmbed,
    UpdateWriteNote,
    UpdateIndexUpsert,
    UpdateFinish,
    // delete
    DeleteIdArg,
    DeleteExistsCheck,
    Delete,
    // link
    LinkInput,
    LinkValidate,
    LinkWriteNote,
    LinkCreateLinks,
    LinkFinish,
    // reindex
    ReindexList,
    ReindexNext,
    DetectChange,
    ReindexEmbed,
    ReindexIndexUpsert,
    ReplaceLinks,
    PruneOrphans,
    ReindexFinish,
    // help
    HelpInput,
    HelpPrint,
}

/// Builds a node together with the router that maps every outcome to `Next::To` or `Next::End`.
fn node<E>(id: Id) -> Routed<State, E, Id>
where
    E: Clock + Console + Embedder + Index + NoteStore + Stdin + 'static,
{
    match id {
        Id::Dispatch => Routed::new(DispatchNode, |o| match o {
            DispatchOutcome::Search => Next::To(Id::SearchInput),
            DispatchOutcome::Create => Next::To(Id::CreateInput),
            DispatchOutcome::Get => Next::To(Id::GetIdArg),
            DispatchOutcome::Update => Next::To(Id::UpdateIdArg),
            DispatchOutcome::Delete => Next::To(Id::DeleteIdArg),
            DispatchOutcome::Link => Next::To(Id::LinkInput),
            DispatchOutcome::Reindex => Next::To(Id::ReindexList),
            DispatchOutcome::Help => Next::To(Id::HelpInput),
        }),
        Id::Usage => Routed::new(UsageNode, |UsageOutcome::Usage| Next::End),

        // search
        Id::SearchInput => Routed::new(SearchInputNode, |o| match o {
            SearchInputOutcome::Given => Next::To(Id::SearchKeyword),
            SearchInputOutcome::Missing => Next::To(Id::Usage),
        }),
        Id::SearchKeyword => Routed::new(SearchKeywordNode, |o| match o {
            SearchKeywordOutcome::Done => Next::To(Id::SearchEmbed),
            SearchKeywordOutcome::Failed => Next::End,
        }),
        Id::SearchEmbed => Routed::new(EmbedNode, |EmbedOutcome::Done| {
            Next::To(Id::SearchSemantic)
        }),
        Id::SearchSemantic => Routed::new(SearchSemanticNode, |o| match o {
            SearchSemanticOutcome::Done => Next::To(Id::MergeRank),
            SearchSemanticOutcome::Failed => Next::End,
        }),
        Id::MergeRank => Routed::new(MergeRankNode, |MergeRankOutcome::Done| Next::End),

        // create
        Id::CreateInput => Routed::new(CreateInputNode, |o| match o {
            CreateInputOutcome::Valid => Next::To(Id::CreateInit),
            CreateInputOutcome::Invalid => Next::To(Id::Usage),
        }),
        Id::CreateInit => Routed::new(CreateInitNode, |CreateInitOutcome::Done| {
            Next::To(Id::CreateEmbed)
        }),
        Id::CreateEmbed => Routed::new(EmbedNode, |EmbedOutcome::Done| {
            Next::To(Id::CreateWriteNote)
        }),
        Id::CreateWriteNote => Routed::new(WriteNoteNode, |o| match o {
            WriteNoteOutcome::Written => Next::To(Id::CreateIndexUpsert),
            WriteNoteOutcome::Failed => Next::End,
        }),
        Id::CreateIndexUpsert => Routed::new(IndexUpsertNode, |o| match o {
            IndexUpsertOutcome::Indexed => Next::To(Id::CreateLinks),
            IndexUpsertOutcome::Failed => Next::End,
        }),
        Id::CreateLinks => Routed::new(CreateLinksNode, |o| match o {
            CreateLinksOutcome::Recorded => Next::To(Id::CreateFinish),
            CreateLinksOutcome::Failed => Next::End,
        }),
        Id::CreateFinish => Routed::new(CreateFinishNode, |CreateFinishOutcome::Done| Next::End),

        // get
        Id::GetIdArg => Routed::new(IdArgNode::new(), |o| match o {
            IdArgOutcome::Given => Next::To(Id::GetExistsCheck),
            IdArgOutcome::Missing => Next::To(Id::Usage),
        }),
        Id::GetExistsCheck => Routed::new(ExistsCheckNode, |o| match o {
            ExistsCheckOutcome::Found => Next::To(Id::Get),
            ExistsCheckOutcome::Missing => Next::End,
        }),
        Id::Get => Routed::new(GetNode, |o| match o {
            GetOutcome::Done | GetOutcome::Failed => Next::End,
        }),

        // update
        Id::UpdateIdArg => Routed::new(
            IdArgNode::with_usage(r#"Usage: echo '{"body":"..."}' | azk update <id>"#),
            |o| match o {
                IdArgOutcome::Given => Next::To(Id::UpdateInput),
                IdArgOutcome::Missing => Next::To(Id::Usage),
            },
        ),
        Id::UpdateInput => Routed::new(UpdateInputNode, |o| match o {
            UpdateInputOutcome::Parsed => Next::To(Id::UpdateExistsCheck),
            UpdateInputOutcome::Invalid => Next::To(Id::Usage),
        }),
        Id::UpdateExistsCheck => Routed::new(ExistsCheckNode, |o| match o {
            ExistsCheckOutcome::Found => Next::To(Id::UpdateMerge),
            ExistsCheckOutcome::Missing => Next::End,
        }),
        Id::UpdateMerge => Routed::new(UpdateMergeNode, |UpdateMergeOutcome::Done| {
            Next::To(Id::UpdateEmbed)
        }),
        Id::UpdateEmbed => Routed::new(EmbedNode, |EmbedOutcome::Done| {
            Next::To(Id::UpdateWriteNote)
        }),
        Id::UpdateWriteNote => Routed::new(WriteNoteNode, |o| match o {
            WriteNoteOutcome::Written => Next::To(Id::UpdateIndexUpsert),
            WriteNoteOutcome::Failed => Next::End,
        }),
        Id::UpdateIndexUpsert => Routed::new(IndexUpsertNode, |o| match o {
            IndexUpsertOutcome::Indexed => Next::To(Id::UpdateFinish),
            IndexUpsertOutcome::Failed => Next::End,
        }),
        Id::UpdateFinish => Routed::new(UpdateFinishNode, |UpdateFinishOutcome::Done| Next::End),

        // delete
        Id::DeleteIdArg => Routed::new(IdArgNode::new(), |o| match o {
            IdArgOutcome::Given => Next::To(Id::DeleteExistsCheck),
            IdArgOutcome::Missing => Next::To(Id::Usage),
        }),
        Id::DeleteExistsCheck => Routed::new(ExistsCheckNode, |o| match o {
            ExistsCheckOutcome::Found => Next::To(Id::Delete),
            ExistsCheckOutcome::Missing => Next::End,
        }),
        Id::Delete => Routed::new(DeleteNode, |o| match o {
            DeleteOutcome::Done | DeleteOutcome::Failed => Next::End,
        }),

        // link
        Id::LinkInput => Routed::new(LinkInputNode, |o| match o {
            LinkInputOutcome::Given => Next::To(Id::LinkValidate),
            LinkInputOutcome::Missing => Next::To(Id::Usage),
        }),
        Id::LinkValidate => Routed::new(LinkValidateNode, |o| match o {
            LinkValidateOutcome::Valid => Next::To(Id::LinkWriteNote),
            LinkValidateOutcome::Invalid => Next::End,
        }),
        Id::LinkWriteNote => Routed::new(WriteNoteNode, |o| match o {
            WriteNoteOutcome::Written => Next::To(Id::LinkCreateLinks),
            WriteNoteOutcome::Failed => Next::End,
        }),
        Id::LinkCreateLinks => Routed::new(CreateLinksNode, |o| match o {
            CreateLinksOutcome::Recorded => Next::To(Id::LinkFinish),
            CreateLinksOutcome::Failed => Next::End,
        }),
        Id::LinkFinish => Routed::new(LinkFinishNode, |LinkFinishOutcome::Done| Next::End),

        // reindex
        Id::ReindexList => Routed::new(ReindexListNode, |o| match o {
            ReindexListOutcome::Listed => Next::To(Id::ReindexNext),
            ReindexListOutcome::Failed => Next::End,
        }),
        Id::ReindexNext => Routed::new(ReindexNextNode, |o| match o {
            ReindexNextOutcome::Note => Next::To(Id::DetectChange),
            ReindexNextOutcome::Done => Next::To(Id::PruneOrphans),
        }),
        Id::DetectChange => Routed::new(DetectChangeNode, |o| match o {
            DetectChangeOutcome::Read => Next::To(Id::ReindexEmbed),
            DetectChangeOutcome::Vanished => Next::To(Id::ReindexNext),
            DetectChangeOutcome::Failed => Next::End,
        }),
        Id::ReindexEmbed => Routed::new(EmbedNode, |EmbedOutcome::Done| {
            Next::To(Id::ReindexIndexUpsert)
        }),
        Id::ReindexIndexUpsert => Routed::new(IndexUpsertNode, |o| match o {
            IndexUpsertOutcome::Indexed => Next::To(Id::ReplaceLinks),
            IndexUpsertOutcome::Failed => Next::End,
        }),
        Id::ReplaceLinks => Routed::new(ReplaceLinksNode, |o| match o {
            ReplaceLinksOutcome::Replaced => Next::To(Id::ReindexNext),
            ReplaceLinksOutcome::Failed => Next::End,
        }),
        Id::PruneOrphans => Routed::new(PruneOrphansNode, |o| match o {
            PruneOrphansOutcome::Pruned => Next::To(Id::ReindexFinish),
            PruneOrphansOutcome::Failed => Next::End,
        }),
        Id::ReindexFinish => Routed::new(ReindexFinishNode, |ReindexFinishOutcome::Done| Next::End),

        // help
        Id::HelpInput => Routed::new(HelpInputNode, |o| match o {
            HelpInputOutcome::Known => Next::To(Id::HelpPrint),
            HelpInputOutcome::Unknown => Next::To(Id::Usage),
        }),
        Id::HelpPrint => Routed::new(HelpPrintNode, |HelpPrintOutcome::Done| Next::End),
    }
}

/// Declares the program: its entry node and the node factory.
fn azk_graph<E>() -> Graph<State, E, Id>
where
    E: Clock + Console + Embedder + Index + NoteStore + Stdin + 'static,
{
    Graph::new(Id::Dispatch, node)
}

/// Exit 1 only for a bad invocation (`Usage`); operational failures already printed `{"error": ...}`
/// to stdout and exit 0.
fn exit_code(exit: &Exit<State, Id>) -> ExitCode {
    if exit.last_node == Id::Usage {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    let mut env = SystemEnv;
    let state = State::new(std::env::args().skip(1));
    let exit = azk_graph().run(state, &mut env);
    exit_code(&exit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::{ScriptedEnv, note};
    use model::{GraphLink, Hit, Link, NoteLink};
    use serde_json::json;

    fn run(args: &[&str], env: &mut ScriptedEnv) -> Exit<State, Id> {
        azk_graph().run(State::new(args.iter().copied()), env)
    }

    // --- create ---

    fn with_stdin(text: &str) -> ScriptedEnv {
        ScriptedEnv {
            stdin: Some(text.into()),
            vector: Some(vec![1.0, 0.0]),
            ..ScriptedEnv::default()
        }
    }

    #[test]
    fn create_writes_file_index_links_then_prints_the_summary() {
        let mut env = with_stdin(
            r#"{"title":"T","body":"B","tags":["x"],"links":[{"toId":"other","relation":"builds on"}]}"#,
        );

        let exit = run(&["create"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        let written = env.file("new1").unwrap().clone();
        assert_eq!((written.title.as_str(), written.body.as_str()), ("T", "B"));
        assert_eq!(written.created, written.updated);
        assert_eq!(written.links[0].to, "other");
        assert_eq!(env.stored_vector("new1"), Some([1.0, 0.0].as_slice()));
        assert_eq!(env.links[0].from_id, "new1");
        assert_eq!(
            env.printed_json(),
            json!({"id":"new1","title":"T","tags":["x"],"created":written.created,
                   "links":[{"toId":"other","relation":"builds on"}]})
        );
    }

    #[test]
    fn create_without_a_vector_when_the_host_is_unreachable() {
        let mut env = ScriptedEnv {
            vector: None,
            ..with_stdin(r#"{"title":"T","body":"B"}"#)
        };

        let exit = run(&["create"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        assert_eq!(env.stored_vector("new1"), None);
        assert!(env.indexed.contains_key("new1"));
    }

    #[test]
    fn create_malformed_json_goes_to_usage() {
        let mut env = with_stdin("not json");

        let exit = run(&["create"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(exit.last_node, Id::Usage);
        assert_eq!(
            exit.state.usage.as_deref(),
            Some(r#"{"error":"invalid JSON on stdin"}"#)
        );
        assert_eq!(env.eprinted(), [r#"{"error":"invalid JSON on stdin"}"#]);
        assert!(env.printed().is_empty());
    }

    #[test]
    fn create_missing_body_goes_to_usage() {
        let mut env = with_stdin(r#"{"title":"T"}"#);

        let exit = run(&["create"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert!(
            exit.state
                .usage
                .unwrap()
                .contains("title and body are required")
        );
        assert!(env.files.is_empty());
    }

    #[test]
    fn create_index_failure_prints_an_error_and_exits_zero() {
        let mut env = ScriptedEnv {
            fail_index: true,
            ..with_stdin(r#"{"title":"T","body":"B"}"#)
        };

        let exit = run(&["create"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        assert_eq!(exit.state.error.as_deref(), Some("index is broken"));
        assert_eq!(env.printed_json(), json!({"error":"index is broken"}));
        assert!(
            env.file("new1").is_some(),
            "file is written before the index"
        );
    }

    #[test]
    fn create_dangling_links_are_not_validated() {
        let mut env =
            with_stdin(r#"{"title":"T","body":"B","links":[{"toId":"nope","relation":"r"}]}"#)
                .with_note(note("x", "X", "x"));

        let exit = run(&["create"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.error, None);
        assert_eq!(env.links.len(), 1);
    }

    // --- delete ---

    #[test]
    fn delete_removes_file_entry_and_links_in_both_directions() {
        let mut env = ScriptedEnv::default().with_note(note("a", "A", "x"));
        let link = |to: &str| Link {
            to_id: to.into(),
            relation: "r".into(),
        };
        env.upsert(&note("a", "A", "x"), None).unwrap();
        env.add_links("a", &[link("b")]).unwrap();
        env.add_links("c", &[link("a")]).unwrap();
        env.add_links("c", &[link("d")]).unwrap();

        let exit = run(&["delete", "a"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert!(env.file("a").is_none());
        assert!(!env.indexed.contains_key("a"));
        assert_eq!(
            env.links,
            [GraphLink {
                from_id: "c".into(),
                to_id: "d".into(),
                relation: "r".into()
            }]
        );
        assert_eq!(env.printed_json(), json!({"id":"a","deleted":true}));
    }

    #[test]
    fn delete_missing_note_is_an_error_value() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["delete", "nope"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        assert_eq!(env.printed_json(), json!({"error":"note nope not found"}));
    }

    #[test]
    fn delete_no_id_prints_usage() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["delete"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(exit.state.usage.as_deref(), Some("Usage: azk delete <id>"));
    }

    // --- get ---

    #[test]
    fn get_prints_the_note_with_links_in_both_directions() {
        let mut env = ScriptedEnv::default().with_note(note("a", "A", "body"));
        env.links.extend([
            GraphLink {
                from_id: "a".into(),
                to_id: "b".into(),
                relation: "r".into(),
            },
            GraphLink {
                from_id: "c".into(),
                to_id: "a".into(),
                relation: "s".into(),
            },
            GraphLink {
                from_id: "c".into(),
                to_id: "d".into(),
                relation: "t".into(),
            },
        ]);

        let exit = run(&["get", "a"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        let out = env.printed_json();
        assert_eq!(out["body"], "body");
        assert_eq!(out["links"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn get_missing_note_is_an_error_value_not_usage() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["get", "nope"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        assert_eq!(env.printed_json(), json!({"error":"note nope not found"}));
    }

    #[test]
    fn get_no_id_prints_usage_to_stderr() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["get"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(exit.state.usage.as_deref(), Some("Usage: azk get <id>"));
        assert_eq!(env.eprinted(), ["Usage: azk get <id>"]);
        assert!(env.printed().is_empty());
    }

    // --- help & dispatch ---

    #[test]
    fn no_argument_prints_the_general_guide_as_plain_text() {
        let mut env = ScriptedEnv::default();

        let exit = run(&[], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(env.printed().len(), 1);
        assert!(env.printed()[0].starts_with("# azk\n"));
    }

    #[test]
    fn help_no_argument_prints_the_general_guide() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["help"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(env.printed().len(), 1);
        assert!(env.printed()[0].starts_with("# azk\n"));
    }

    #[test]
    fn help_verb_prints_its_guide_case_insensitively() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["help", "SEARCH"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.topic, "search");
        assert!(env.printed()[0].starts_with("# azk search"));
    }

    #[test]
    fn help_unknown_verb_lists_the_ones_with_guides_and_exits_one() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["help", "frobnicate"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        let usage = exit.state.usage.unwrap();
        assert!(usage.contains("search") && usage.contains("reindex"));
        assert!(env.printed().is_empty());
        assert_eq!(env.eprinted(), [usage]);
    }

    #[test]
    fn unknown_top_level_verb_prints_help_usage_and_exits_one() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["frobnicate"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(exit.last_node, Id::Usage);
        let usage = exit.state.usage.unwrap();
        assert!(usage.contains("Usage: azk help"));
        assert_eq!(env.eprinted(), [usage]);
    }

    #[test]
    fn every_verb_has_a_guide() {
        for verb in [
            "search", "create", "get", "update", "delete", "link", "reindex", "help",
        ] {
            let mut env = ScriptedEnv::default();
            let exit = run(&["help", verb], &mut env);
            assert_eq!(exit_code(&exit), ExitCode::SUCCESS, "{verb}");
            assert_eq!(exit.state.usage, None, "{verb}");
            assert!(
                env.printed()[0].starts_with(&format!("# azk {verb}")),
                "{verb}"
            );
        }
    }

    // --- link ---

    fn link_env() -> ScriptedEnv {
        ScriptedEnv::default()
            .with_note(note("a", "A", "x"))
            .with_note(note("b", "B", "y"))
    }

    #[test]
    fn link_writes_the_frontmatter_and_the_graph_but_does_not_reindex() {
        let mut env = link_env();

        let exit = run(&["link", "a", "b", "builds on"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        let source = env.file("a").unwrap();
        assert_eq!(source.links[0].to, "b");
        assert_eq!(env.links.len(), 1);
        assert!(env.indexed.is_empty());
        assert!(env.embedded.is_empty());
        assert_eq!(
            env.printed_json(),
            json!({"fromId":"a","toId":"b","relation":"builds on","linked":true})
        );
    }

    #[test]
    fn linking_twice_does_not_duplicate_the_link() {
        let mut env = link_env();

        run(&["link", "a", "b", "r"], &mut env);
        run(&["link", "a", "b", "r"], &mut env);

        assert_eq!(env.file("a").unwrap().links.len(), 1);
        assert_eq!(env.links.len(), 1);
    }

    #[test]
    fn link_both_ends_must_exist() {
        for args in [
            ["link", "a", "zzz", "r"],
            ["link", "zzz", "b", "r"],
        ] {
            let mut env = link_env();

            let exit = run(&args, &mut env);

            assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
            assert_eq!(exit.state.usage, None);
            assert_eq!(env.printed_json(), json!({"error":"note zzz not found"}));
            assert!(env.links.is_empty());
            assert!(env.file("a").unwrap().links.is_empty());
        }
    }

    #[test]
    fn link_fewer_than_three_arguments_print_usage() {
        let mut env = link_env();

        let exit = run(&["link", "a", "b"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert!(exit.state.usage.unwrap().starts_with("Usage: azk link"));
        assert!(env.printed().is_empty());
    }

    // --- reindex ---

    #[test]
    fn reindex_indexes_new_notes_embedding_each_body_and_rebuilding_links() {
        let mut a = note("a", "A", "body a");
        a.links.push(NoteLink {
            to: "b".into(),
            relation: "r".into(),
        });
        let mut env = ScriptedEnv {
            vector: Some(vec![1.0]),
            ..ScriptedEnv::default()
        }
        .with_note(a)
        .with_note(note("b", "B", "body b"));

        let exit = run(&["reindex"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(
            env.printed_json(),
            json!({"indexed":2,"updated":0,"removed":0,"total":2})
        );
        assert_eq!(env.embedded, ["body a", "body b"]);
        assert_eq!(
            env.links,
            [GraphLink {
                from_id: "a".into(),
                to_id: "b".into(),
                relation: "r".into()
            }]
        );
    }

    #[test]
    fn reindex_unchanged_note_is_not_re_embedded_nor_loses_its_vector_but_links_are_rebuilt() {
        let mut env = ScriptedEnv {
            vector: Some(vec![1.0]),
            ..ScriptedEnv::default()
        }
        .with_note(note("a", "A", "same"))
        .with_note(note("b", "B", "will change"));
        run(&["reindex"], &mut env);
        env.embedded.clear();
        env.printed.clear();
        let mut edited = note("b", "B", "changed");
        edited.links.push(NoteLink {
            to: "a".into(),
            relation: "r".into(),
        });
        env.write_for_test(edited);

        run(&["reindex"], &mut env);

        assert_eq!(
            env.printed_json(),
            json!({"indexed":0,"updated":1,"removed":0,"total":2})
        );
        assert_eq!(
            env.embedded,
            ["changed"],
            "one note's body must not leak into the next"
        );
        assert_eq!(env.stored_vector("a"), Some([1.0].as_slice()));
        assert_eq!(env.links.len(), 1);
    }

    #[test]
    fn reindex_without_an_embeddings_host_still_rebuilds_the_index() {
        let mut env = ScriptedEnv::default().with_note(note("a", "A", "x"));

        run(&["reindex"], &mut env);

        assert!(env.indexed.contains_key("a"));
        assert_eq!(env.stored_vector("a"), None);
    }

    #[test]
    fn reindex_prunes_entries_whose_file_is_gone() {
        let mut env = ScriptedEnv::default()
            .with_note(note("a", "A", "x"))
            .with_note(note("b", "B", "y"));
        run(&["reindex"], &mut env);
        env.files.remove("b");
        env.printed.clear();

        run(&["reindex"], &mut env);

        assert_eq!(env.printed_json()["removed"], 1);
        assert!(!env.indexed.contains_key("b"));
    }

    #[test]
    fn reindex_an_empty_notes_directory_is_fine() {
        let mut env = ScriptedEnv::default();

        run(&["reindex"], &mut env);

        assert_eq!(
            env.printed_json(),
            json!({"indexed":0,"updated":0,"removed":0,"total":0})
        );
    }

    #[test]
    fn reindex_index_failure_abandons_the_queue_with_an_error_value() {
        let mut env = ScriptedEnv {
            fail_index: true,
            ..ScriptedEnv::default()
        }
        .with_note(note("a", "A", "x"))
        .with_note(note("b", "B", "y"));

        let exit = run(&["reindex"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.error.as_deref(), Some("index is broken"));
        assert_eq!(env.printed_json(), json!({"error":"index is broken"}));
        assert_eq!(
            exit.state.remaining_ids.len(),
            1,
            "the rest of the queue is abandoned"
        );
    }

    // --- search ---

    fn search_hit(id: &str) -> Hit {
        Hit {
            id: id.into(),
            title: id.to_uppercase(),
            tags: Vec::new(),
            created: "c".into(),
            score: 0.0,
        }
    }

    fn search_ids(env: &ScriptedEnv) -> Vec<String> {
        env.printed_json()
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h["id"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn search_blends_both_rankings_and_embeds_the_query() {
        let mut env = ScriptedEnv {
            vector: Some(vec![1.0]),
            keyword_hits: vec![search_hit("a"), search_hit("b")],
            semantic_hits: vec![search_hit("b"), search_hit("c")],
            ..ScriptedEnv::default()
        };

        let exit = run(&["search", "state machines"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(search_ids(&env), ["b", "a", "c"]);
        assert_eq!(env.embedded, ["state machines"]);
        assert_eq!(exit.state.limit, Some(5));
        assert!(env.printed_json()[0].get("body").is_none());
    }

    #[test]
    fn search_degrades_to_keyword_only_without_an_embeddings_host() {
        let mut env = ScriptedEnv {
            vector: None,
            keyword_hits: vec![search_hit("a")],
            semantic_hits: vec![search_hit("zzz")],
            ..ScriptedEnv::default()
        };

        run(&["search", "q"], &mut env);

        assert_eq!(search_ids(&env), ["a"]);
    }

    #[test]
    fn search_semantic_alone_can_surface_a_note() {
        let mut env = ScriptedEnv {
            vector: Some(vec![1.0]),
            semantic_hits: vec![search_hit("s")],
            ..ScriptedEnv::default()
        };

        run(&["search", "q"], &mut env);

        assert_eq!(search_ids(&env), ["s"]);
    }

    #[test]
    fn search_the_limit_argument_caps_results() {
        let mut env = ScriptedEnv {
            keyword_hits: vec![search_hit("a"), search_hit("b"), search_hit("c")],
            ..ScriptedEnv::default()
        };

        run(&["search", "q", "2"], &mut env);

        assert_eq!(search_ids(&env), ["a", "b"]);
    }

    #[test]
    fn search_no_results_print_an_empty_array() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["search", "q"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        assert_eq!(env.printed_json(), json!([]));
    }

    #[test]
    fn search_missing_query_prints_usage() {
        let mut env = ScriptedEnv::default();

        let exit = run(&["search"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert!(
            exit.state
                .usage
                .unwrap()
                .starts_with("Usage: azk search")
        );
        assert!(env.printed().is_empty());
        assert_eq!(env.eprinted().len(), 1);
    }

    #[test]
    fn search_index_error_prints_error_json_and_exits_zero() {
        let mut env = ScriptedEnv {
            fail_index_reads: true,
            ..ScriptedEnv::default()
        };

        let exit = run(&["search", "q"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.error.as_deref(), Some("index is unreadable"));
        assert_eq!(env.printed_json(), json!({"error":"index is unreadable"}));
    }

    // --- update ---

    fn update_env(stdin: &str) -> ScriptedEnv {
        let mut env = ScriptedEnv {
            stdin: Some(stdin.into()),
            vector: Some(vec![0.0, 1.0]),
            ..ScriptedEnv::default()
        }
        .with_note(note("a", "Old", "old body"));
        env.upsert(&note("a", "Old", "old body"), Some(&[1.0, 0.0]))
            .unwrap();
        env
    }

    #[test]
    fn update_new_body_is_re_embedded_and_the_vector_replaced() {
        let mut env = update_env(r#"{"body":"new body"}"#);

        let exit = run(&["update", "a"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        let written = env.file("a").unwrap();
        assert_eq!(
            (written.title.as_str(), written.body.as_str()),
            ("Old", "new body")
        );
        assert_eq!(written.updated, "2026-02-02T00:00:00.000Z");
        assert_eq!(env.embedded, ["new body"]);
        assert_eq!(env.stored_vector("a"), Some([0.0, 1.0].as_slice()));
        assert_eq!(env.printed_json(), json!({"id":"a","updated":true}));
    }

    #[test]
    fn update_title_only_edit_neither_embeds_nor_discards_the_vector() {
        let mut env = update_env(r#"{"title":"New"}"#);

        run(&["update", "a"], &mut env);

        assert_eq!(env.file("a").unwrap().title, "New");
        assert!(env.embedded.is_empty());
        assert_eq!(env.stored_vector("a"), Some([1.0, 0.0].as_slice()));
    }

    #[test]
    fn update_empty_object_is_a_no_op_update() {
        let mut env = update_env("{}");

        let exit = run(&["update", "a"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        assert_eq!(env.file("a").unwrap().body, "old body");
        assert_eq!(env.printed_json(), json!({"id":"a","updated":true}));
    }

    #[test]
    fn update_missing_id_prints_its_own_usage_line() {
        let mut env = update_env("{}");

        let exit = run(&["update"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert!(exit.state.usage.unwrap().contains("azk update <id>"));
        assert_eq!(env.eprinted().len(), 1);
    }

    #[test]
    fn update_malformed_json_goes_to_usage() {
        let mut env = update_env("nope");

        let exit = run(&["update", "a"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(
            exit.state.usage.as_deref(),
            Some(r#"{"error":"invalid JSON on stdin"}"#)
        );
        assert_eq!(env.file("a").unwrap().title, "Old");
    }

    #[test]
    fn update_unknown_id_is_an_error_value() {
        let mut env = update_env("{}");

        let exit = run(&["update", "zzz"], &mut env);

        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(exit.state.usage, None);
        assert_eq!(env.printed_json(), json!({"error":"note zzz not found"}));
    }
}
