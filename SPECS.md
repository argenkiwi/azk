# Program Specifications

This program is the `azk` Zettelkasten CLI built as an [anda](https://github.com/argenkiwi/anda) graph. Notes persist as Markdown files with YAML frontmatter under `notes/<id>.md` (the source of truth); `.azk/azk.db` is a derived, gitignored SQLite index (full-text search, optional semantic embeddings, and a link graph), fully rebuildable from the notes by `reindex`.

## Usage

```
azk                                   # same as `azk help`
azk search "<query>" [limit]
azk create                            # reads JSON on stdin
azk get <id>
azk update <id>                       # reads partial JSON on stdin
azk delete <id>
azk link <fromId> <toId> "<relation>"
azk reindex
azk help [verb]
```

- Every verb except `help` prints a single JSON value to stdout. Usage messages go to stderr.
- **Exit code**: the process exits with status `1` only when ending at `USAGE` (a bad invocation such as missing arguments, malformed stdin JSON, or an unknown verb). Internal/operational failures (a missing note, an unreadable file, a failing index) print `{ "error": "..." }` to stdout and exit `0`.
- Whenever both `notes/` and `.azk/azk.db` are modified (`create`, `update`, `link`, `delete`), the Markdown file is written/removed before the derived index is touched.

## Graph Routing

- **Dispatch** (`DISPATCH`): Entry node. Reads `args[0]` case-insensitively, records `verb` and strips it from `args`, then routes to the matching verb's entry node. Empty args or an unknown verb route to `HELP_INPUT` (unknown verbs remain in `args` so `HELP_INPUT` rejects them with usage).
- **Usage** (`USAGE`): Shared terminal node. Prints `usage` to stderr and ends with exit status `1`.

### `search`
`SEARCH_INPUT` -> `SEARCH_KEYWORD` -> `SEARCH_EMBED` -> `SEARCH_SEMANTIC` -> `MERGE_RANK`
- `SEARCH_INPUT`: Reads `query` and optional `limit` (default `5`). Missing query -> `USAGE`.
- `SEARCH_KEYWORD`: Runs FTS5 keyword search, scores by rank position (`1 / (60 + rank + 1)`), and queues `query` for embedding. Index error -> prints `{ "error" }` and ends.
- `SEARCH_EMBED` (shared `EmbedNode`): Embeds `text_to_embed` if present; unreachable host yields `None` without error.
- `SEARCH_SEMANTIC`: Runs cosine similarity search against the query vector (or yields empty when `None`). Index error -> prints `{ "error" }` and ends.
- `MERGE_RANK`: Blends keyword and semantic scores additively, truncates to `limit`, and prints the JSON array (or `[]`).

### `create`
`CREATE_INPUT` -> `CREATE_INIT` -> `CREATE_EMBED` -> `CREATE_WRITE_NOTE` -> `CREATE_INDEX_UPSERT` -> `CREATE_LINKS` -> `CREATE_FINISH`
- `CREATE_INPUT`: Reads `{ title, body, tags?, links? }` JSON on stdin. Missing `title`/`body` or invalid JSON -> queues JSON error on `usage` -> `USAGE`.
- `CREATE_INIT`: Generates a fresh `id` and matching `created`/`updated` timestamps, builds `note`, sets `from_id`, and queues `body` in `text_to_embed`. Does not validate `links` targets.
- `CREATE_EMBED` (shared `EmbedNode`): Embeds the note body if an embeddings host is reachable.
- `CREATE_WRITE_NOTE` (shared `WriteNoteNode`): Writes `notes/<id>.md`. Write failure -> prints `{ "error" }` and ends.
- `CREATE_INDEX_UPSERT` (shared `IndexUpsertNode`): Upserts note metadata, body hash, and optional embedding into SQLite. Index failure -> prints `{ "error" }` and ends.
- `CREATE_LINKS` (shared `CreateLinksNode`): Records pending links out of `from_id`. Index failure -> prints `{ "error" }` and ends.
- `CREATE_FINISH`: Prints `{ id, title, tags, created, links }`.

### `get`
`GET_ID_ARG` -> `GET_EXISTS_CHECK` -> `GET`
- `GET_ID_ARG` (shared `IdArgNode`): Reads `id` from `args[0]`; missing -> `USAGE` (`Usage: azk get <id>`).
- `GET_EXISTS_CHECK` (shared `ExistsCheckNode`): Reads `notes/<id>.md` into `note`; missing or unreadable -> prints `{ "error" }` and ends.
- `GET`: Queries `links_for(id)` in both directions and prints `{ id, title, tags, created, updated, body, links }`.

### `update`
`UPDATE_ID_ARG` -> `UPDATE_INPUT` -> `UPDATE_EXISTS_CHECK` -> `UPDATE_MERGE` -> `UPDATE_EMBED` -> `UPDATE_WRITE_NOTE` -> `UPDATE_INDEX_UPSERT` -> `UPDATE_FINISH`
- `UPDATE_ID_ARG` (shared `IdArgNode` with custom usage): Reads `id` from `args[0]`; missing -> `USAGE`.
- `UPDATE_INPUT`: Reads partial `{ title?, body?, tags? }` JSON from stdin (`{}` is valid). Malformed JSON -> `USAGE`.
- `UPDATE_EXISTS_CHECK` (shared `ExistsCheckNode`): Reads existing note; missing or unreadable -> prints `{ "error" }` and ends.
- `UPDATE_MERGE`: Applies supplied fields, stamps `updated`, and queues `body` in `text_to_embed` **only** when a new body was supplied (so title/tag edits keep the stored embedding).
- `UPDATE_EMBED` -> `UPDATE_WRITE_NOTE` -> `UPDATE_INDEX_UPSERT` -> `UPDATE_FINISH` (prints `{ id, updated: true }`).

### `delete`
`DELETE_ID_ARG` -> `DELETE_EXISTS_CHECK` -> `DELETE`
- `DELETE_ID_ARG` (shared `IdArgNode`): Reads `id`; missing -> `USAGE`.
- `DELETE_EXISTS_CHECK` (shared `ExistsCheckNode`): Verifies the note exists.
- `DELETE`: Removes `notes/<id>.md` first, then deletes the note and all incoming/outgoing links from the index, and prints `{ id, deleted: true }`.

### `link`
`LINK_INPUT` -> `LINK_VALIDATE` -> `LINK_WRITE_NOTE` -> `LINK_CREATE_LINKS` -> `LINK_FINISH`
- `LINK_INPUT`: Reads `<fromId> <toId> <relation>` from `args`. Fewer than 3 args -> `USAGE`.
- `LINK_VALIDATE`: Reads both source and target notes (missing either -> prints `{ "error" }` and ends), appends `{ to, relation }` to source frontmatter if absent, and prepares `links`.
- `LINK_WRITE_NOTE` -> `LINK_CREATE_LINKS` -> `LINK_FINISH` (prints `{ fromId, toId, relation, linked: true }`). Deliberately skips re-embedding or re-upserting the note's search entry.

### `reindex`
`REINDEX_LIST` -> `REINDEX_NEXT` -> (`DETECT_CHANGE` -> `REINDEX_EMBED` -> `REINDEX_INDEX_UPSERT` -> `REPLACE_LINKS` -> `REINDEX_NEXT`) -> `PRUNE_ORPHANS` -> `REINDEX_FINISH`
- `REINDEX_LIST`: Lists `notes/*.md`, seeds `all_ids` and `remaining_ids`, and zeroes counters.
- `REINDEX_NEXT`: Pops the next `id`; transitions to `DETECT_CHANGE` or `PRUNE_ORPHANS` when empty.
- `DETECT_CHANGE`: Reads the note (if vanished, loops back to `REINDEX_NEXT`) and compares `body_hash` against the index. Increments `indexed` or `updated` and sets `text_to_embed` only when changed (clearing it otherwise).
- `REINDEX_EMBED` -> `REINDEX_INDEX_UPSERT` -> `REPLACE_LINKS` (rebuilds outgoing links from frontmatter on every note) -> loops back to `REINDEX_NEXT`. Any store/index error prints `{ "error" }`, abandons the rest of the queue, and exits `0`.
- `PRUNE_ORPHANS`: Drops index entries whose id is not in `all_ids` and sets `removed`.
- `REINDEX_FINISH`: Prints `{ indexed, updated, removed, total }`.

### `help`
`HELP_INPUT` -> `HELP_PRINT`
- `HELP_INPUT`: Resolves `args[0]` case-insensitively (default `"general"`). Unknown verb -> queues `Usage: azk help [...]` -> `USAGE`.
- `HELP_PRINT`: Prints the compiled-in Markdown guide from `src/guides/` as plain text.

## Shared State

- `args`: Remaining command-line arguments.
- `verb`: Parsed `Verb` (`Search`, `Create`, `Get`, `Update`, `Delete`, `Link`, `Reindex`, `Help`).
- `usage`: Usage message queued for `USAGE` (triggers exit `1`).
- `error`: Error message already printed as `{ "error": ... }`.
- `id`, `note`, `title`, `body`, `tags`: Note identity, loaded/assembled note, and input fields.
- `from_id`, `to_id`, `relation`, `links`: Link input and caller-form link list.
- `text_to_embed`, `embedding`: Pending text and resulting embedding vector.
- `query`, `limit`, `keyword_results`, `semantic_results`: Search parameters and candidate rankings.
- `all_ids`, `remaining_ids`, `indexed`, `updated`, `total`, `removed`: Reindex queue and counters.
- `topic`: Help guide topic.
