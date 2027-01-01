# AGENTS.md

`mm` is a single-crate Rust CLI that generates a deterministic, path-based
Conventional Commit message from Git changes and commits it. No AI or network
calls; keep it that way. Package: `mm`; binary: `mm`; library: `mm`.

## Commands

Run from the repository root (this directory):

- `./test.sh` — full gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- `cargo test --test cli <substring>` — one integration test, e.g. `cargo test --test cli commits_staged_changes`.
- `cargo test --lib <substring>` — one unit test.
- `cargo build --release` — binary at `target/release/mm`.

Unit tests live in `#[cfg(test)]` modules beside the code; end-to-end tests in
`tests/cli.rs` execute the real binary against temporary Git repositories.

## Orientation

Pipeline (path-based): `cli::run` → `Git::discover` → `Git::changes` →
`config::load` → `commitlint::load` → `Policy` → `generate_msg_with_policy` →
`Git::commit`.

Pipeline (`--chat`): `cli::run` → `Git::discover` → `Git::changes` →
`chat::load` → (format subject with `Policy` if conventional commits enabled) → `Git::commit`.
Chat mode falls back to the full path-based pipeline if copying from chat fails.

- `src/cli.rs` parses arguments by hand (no clap). A new option needs fields in
  `Options`, a `parse_args` arm, `HELP`, and tests.
- Change detection uses `git diff-index --name-status -z`; modules mirror the
  original TypeScript implementation (mapping table in README).
- User-facing CLI reference is `docs/usage.md`; keep its option table and
  behavior in sync with `HELP` in `src/cli.rs`.
- `config.rs` reads `mm.json` from the current directory upward, stopping at
  `$HOME`. `conventionalCommits` defaults to `true`; setting it to `false`
  switches generation to plain descriptions. `autoAdd` defaults to `true`;
  setting it to `false` disables automatically staging all changes (including untracked files)
  when no changes are staged. `MessageFormat` in `generate.rs`
  implements the format switch, with `chore` as the fallback type for unknown or mixed
  paths.
- `project_init_desc` in `generate.rs` yields an init message (no diff-comment body)
  such as `feat: init bun project` when all changes are additions that include the
  files of a `PROJECT_INITS` entry (Python, Go, Java, Rust, PHP, Ruby, frontend, Bun,
  Node.js, then general). `name` and `name.*` match at the repository root, `*.ext` in any directory.
  First match wins, so keep specific entries before general ones.
- `is_dependency_update` in `generate.rs` yields `build(deps): update dependencies`
  when the only changes are updates to files from `DEPENDENCY_FILES`, in any directory,
  including at least one manifest with its own lock file. A version bump that touches
  only `Cargo.toml` and `Cargo.lock` gets this message too; paths cannot tell them apart.
- `diff_body` in `cli.rs` builds the path-based message body: text added to the root
  `README.md` (only when it is modified along with other files), then added code
  comments. Extraction lives in `git.rs`; each part is limited to 256 characters.
- `conventional.rs` picks types from paths, checking specific categories before
  general ones. `message.rs` owns wording, `policy.rs` translates commitlint
  rules, and `commitlint.rs` handles discovery/loading.
- `chat.rs` loads chat context from OpenCode, Antigravity, Claude Code, Codex, Devin / Codeium, Freebuff / Codebuff, Qwen Code, Cursor, Continue, Kilo, or a custom harness file.
  - OpenCode: shells out to `opencode session export <id>` and parses its JSON.
    `--opencode` / `--oc` / `-o` forces OpenCode when other agent logs are also present.
    Auto-detection prioritizes sessions matching the repository working directory
    from OpenCode v1 storage JSON (`storage/project`) and the v2 SQLite database
    (`opencode.db`, queried with the `sqlite3` CLI; `OPENCODE_DB` overrides the path).
    `--chat` uses the session title as the subject and copies the last assistant
    message as the body, matching OpenCode's `/copy`; a completed compaction
    summary wins when it is the last message. Only `text` parts are joined with
    newlines; tool calls, reasoning and system messages are skipped.
    `OPENCODE_SESSION_ID` selects the session, `--chat-session` overrides it.
  - Antigravity: parses JSON Lines transcripts from
    `~/.gemini/antigravity-ide/brain/<id>/.system_generated/logs/transcript.jsonl`.
    `--agy` / `--antigravity` forces Antigravity mode; `--agy-session` selects a
    specific conversation ID or file path. Auto-detection prioritizes logs
    matching the repository path. The subject is the first line of the latest user
    request (from `<USER_REQUEST>`, stripped of `@` file mentions), falling back to
    the first line of the assistant message. The body is all text from the last
    assistant turn (every non-empty `PLANNER_RESPONSE` content, joined by blank lines).
  - Claude Code: parses JSON Lines transcripts from
    `~/.claude/projects/<encoded-project-path>/<session-id>.jsonl` (or `CLAUDE_CONFIG_DIR`).
    `--claude` / `--cc` forces Claude Code mode; `--claude-session` selects a specific session
    ID or file path. Auto-detection matches the repository working directory.
    The subject is the first line of the latest user prompt (ignoring tool results),
    falling back to the first line of the assistant message. The body is the text content
    from the last assistant message.
  - Codex: parses JSON Lines transcripts from
    `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl.zst` (or `.jsonl`, configured via `CODEX_HOME`).
    `--codex` forces Codex mode; `--codex-session` selects a specific session ID or file path.
    Auto-detection matches the repository working directory (via `session_meta.payload.cwd`).
    The subject uses `thread_name` from `session_index.jsonl` if available, falling back
    to the first line of the latest user prompt, falling back to the assistant message.
    The body is the text content from the last assistant message or task completion.
  - Devin / Codeium: reads Devin CLI sessions from the SQLite database at
    `~/.local/share/devin/cli/sessions.db` (via the `sqlite3` CLI), and parses ATIF JSON
    transcripts, JSONL logs, or exported Markdown trajectories from
    `~/.local/share/devin/cli/transcripts`, `~/.config/devin`, `~/.devin/transcripts`,
    `~/.devin/sessions`, `~/.codeium/windsurf/cascade`, or configured via `DEVIN_HOME`,
    `DEVIN_SESSION_ID`, and `DEVIN_SESSIONS_DB` / `DEVIN_DB_PATH`.
    `--devin` / `--codeium` forces Devin mode; `--devin-session` / `--codeium-session` selects a
    specific session ID or file path. Auto-detection prioritizes logs matching the repository path.
    The subject is the session title or first line of the latest user prompt, falling back to the assistant message.
    The body is the text content from the last assistant message (excluding thinking blocks and tool calls).
  - Freebuff / Codebuff: parses `chat-messages.json` transcripts from
    `~/.config/manicode/projects/<project>/chats/<chat-id>/chat-messages.json` (or configured via
    `FREEBUFF_CONFIG_DIR`, `CODEBUFF_CONFIG_DIR`, `FREEBUFF_HOME`, `CODEBUFF_HOME`, `FREEBUFF_SESSION_ID`, `CODEBUFF_SESSION_ID`).
    `--freebuff` / `--codebuff` forces Freebuff mode; `--freebuff-session` / `--codebuff-session` selects a
    specific session ID or file path. Auto-detection prioritizes logs matching the repository path.
    Copying uses only a chat for the current repository path (the project folder
    matching the repository directory); other projects' chats are not copied.
    The subject uses `title` from `chat-meta.json` if available, falling back to the first line of the user prompt,
    falling back to the assistant message. The body is the text content from the last assistant message (excluding reasoning blocks and `<think>` tags).
  - Qwen Code: parses JSON Lines transcripts from
    `~/.qwen/projects/<encoded>/chats/<session>.jsonl` (or `QWEN_HOME`).
    `--qwen` forces Qwen Code mode; `--qwen-session` selects a specific session ID or file path.
    Auto-detection matches the encoded repository path. The subject is the first line
    of the latest user prompt, falling back to the assistant message. The body is the
    text content from the last assistant message.
  - Cursor: parses JSON Lines transcripts from
    `~/.cursor/projects/<encoded>/agent-transcripts/<session>/<session>.jsonl` (or `CURSOR_HOME`).
    `--cursor` forces Cursor mode; `--cursor-session` selects a specific session ID or file path.
    Auto-detection matches the encoded repository path. The subject is the first line of
    the latest user prompt (`<user_query>` tags are stripped), falling back to the assistant
    message. The body is the text content from the last assistant message.
  - Continue: reads session JSON from `~/.continue/sessions/<session>.json` (or
    `CONTINUE_GLOBAL_DIR`). `--continue` forces Continue mode; `--continue-session` selects
    a specific session ID or file path. Auto-detection matches `workspaceDirectory` to the
    repository. The subject is the session title or the first line of the latest user
    prompt; the body is the last assistant message text.
  - Kilo: reads sessions from the SQLite database `~/.local/share/kilo/kilo.db` (via the
    `sqlite3` CLI; `KILO_HOME` and `KILO_DB` override the location). `--kilo` forces Kilo
    mode; `--kilo-session` selects a specific session ID or database path. Auto-detection
    matches the session directory to the repository. The subject is the session title or
    the first line of the latest user prompt; the body is the last assistant text message.
  - Custom harness: `--hn` copies from a file given with `--hn-input <FILE>` (plain text,
    JSON, or JSONL). Plain text: first line is the subject, rest is the body. JSON/JSONL:
    the last assistant message is copied. `--hn-input` is required;
    `mm hn` without it is an error, not a fallback.
  - Smart body sanitization strips conversational filler (e.g. "Sure! I will help you with...", "Here is a summary:"),
    polite sign-offs, tool call and thought residue (XML tags, tool fences, ReAct/CLI markers), and ANSI escape sequences.
  - `--message` overrides the copied subject. A session with no copyable text is
    an error.
  - User file URIs (`file:///Users/user/...` or `file:///home/user/...`) are
    replaced with `~/...` when copying from logs to prevent leaking local user names.
    References to the current repository directory (e.g. `~/w/auto-commit/rust/` or
    `file:///Users/user/.../rust/`) are replaced with `./`.
- `Policy` intentionally supports only rules that shape the single-line header
  (type/scope/length/full stop). In `--chat` mode, the subject header is shaped
  by Policy (inferring `docs` if all changed files are markdown, otherwise `feat`
  if the subject includes `add`/`create`/`implement` keywords, otherwise inferring
  from changes, adjusting case, stripping full stops, and enforcing length)
  when conventional commits are enabled, while the body copies the assistant
  message intact.
- Change selection: staged changes win; otherwise all changes (including untracked
  files) are automatically staged and committed (default `autoAdd: true`). When `autoAdd`
  is set to `false`, tracked worktree changes are committed with `.` as a pathspec and
  untracked files are only included with `--add`. `--print` must not mutate the repository
  (`--add` is skipped in print mode).

## Environment gotchas

- Integration tests need `git` on `PATH` and a writable temp directory.
- Stale build artifacts: if the repo is moved, an existing `target/` can
  retain a compiled `CARGO_BIN_EXE_mm` absolute path from the old location. The
  entire `tests/cli.rs` suite then fails with `run mm: Os { code: 2, ... }`.
  Fix with `cargo clean` (or `touch tests/cli.rs`) before rerunning.
- Node is optional. JavaScript/TypeScript commitlint configs are evaluated with
  `node`, and `extends` needs `@commitlint/load` in the target project, otherwise
  a warning is printed. Node-dependent tests silently return when Node is absent,
  so a green suite does not prove those paths ran.
- Commitlint discovery walks upward and stops at `$HOME`; JSON, YAML and
  `package.json`/`package.yaml` are parsed natively.
- `opencode session export` truncates stdout at 256 KiB when it is a pipe.
  `chat::export_session` redirects the child to a temporary file and removes it
  afterward; do not replace that with `Command::output()`.
- Chat integration tests use a fake Unix `opencode` script on `PATH`; they are
  `#[cfg(unix)]` and do not need a live OpenCode session.
- Output contract: generated message on stdout, errors as `Error: ...` on stderr,
  verbose diagnostics as `[mm] ...` on stderr. `--print` stdout is asserted
  exactly by integration tests.
