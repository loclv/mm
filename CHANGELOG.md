# CHANGELOG

## 0.2.16 - 2027-01-01

- Support OpenCode v2 SQLite database sessions (`opencode.db`) alongside v1 storage sessions.
- Append a path hint when all changed files share one directory.
- Add Qwen Code chat support (`--qwen`, `--qwen-session`, `QWEN_HOME`, `QWEN_SESSION_ID`).
- Add Cursor chat support (`--cursor`, `--cursor-session`, `CURSOR_HOME`, `CURSOR_SESSION_ID`).
- Add Continue chat support (`--continue`, `--continue-session`, `CONTINUE_GLOBAL_DIR`, `CONTINUE_SESSION_ID`).
- Add Kilo chat support (`--kilo`, `--kilo-session`, `KILO_HOME`, `KILO_DB`, `KILO_SESSION_ID`).
- Improve performance with chunked `memmem` scanning in chat log search and `memchr` line splitting in Git parsing.

## 0.2.15 - 2026-12-25

- Sync the in-repo Homebrew formula with the latest release assets.

## 0.2.14 - 2026-12-25

- Copy all assistant text from the last Antigravity turn (every non-empty `PLANNER_RESPONSE` content, joined by blank lines).
- Copy all assistant text blocks from the last Claude Code turn.
- Copy Claude Code and Codex sessions only when the project path matches the current repository.
- Add `claudecode` as an alias for `--claude`, including completions and docs.
- Add added text from the root `README.md` to the generated message body when `README.md` is modified with other files (capped at 256 characters).

## 0.2.13 - 2026-12-05

- Stop imposing an implicit 100-character header limit when a commitlint config `extends` a conventional preset; `header-max-length` now applies only when the configuration sets it explicitly.

## 0.2.12 - 2026-12-04

- Long option names may omit the leading `--`: `mm codex`, `mm print`, `mm staged`, `mm message 'fix: x'`, and `mm codex-session ses_123` work like their dashed forms. Assistant names (`opencode`, `agy`, `antigravity`, `claude`, `codex`, `devin`, `codeium`, `freebuff`, `codebuff`) select a chat source positionally.
- Add `--json` to print the message as JSON (`type`, `scope`, `subject`, `body`, `files`) without committing; implies `--print`.
- Append a first-path hint to counted summaries, e.g. `chore: update 5 files, path: src/main.rs...`.
- Offer bare option names in bash/zsh/fish completions, kept in sync with the parser by a test.

## 0.2.11 - 2026-11-26

- Append added code comments from `git diff` to the auto-generated commit message body (capped at 256 characters).
- Use `memmem` for substring scans in chat URL/path sanitization.
- Fix cargo-binstall packaging: use `tgz` package format.
- Document cargo-binstall `--git` form (crate is not published to crates.io).

## 0.2.10 - 2026-11-25

- Add Devin CLI SQLite session support (`sessions.db`) for `--devin` / `--codeium`.
- Stop scanning `~/.devin` wholesale for transcript files.
- Fix pre-existing clippy lint in `is_tool_marker_line`.
- Improve performance with SIMD-accelerated byte scanning (memchr) in Git parsing and ANSI stripping.
- Document nanobrew installation option.

## 0.2.9 - 2026-11-10

- Fix release tag parsing and configure release notes from this changelog.
- Includes the OpenCode discovery and release runner fixes prepared in 0.2.8.

## 0.2.8 - 2026-11-10

- Restore OpenCode project storage discovery before falling back to unrelated chat logs.
- Isolate CLI tests from inherited assistant session selectors.
- Use a supported Intel macOS runner for release builds.

## 2026-10-28

### Changes

- Enhanced current repository path sanitization in copied AI Agent chat logs to automatically replace occurrences of the current path (such as `~/w/auto-commit/rust/`, raw paths, quoted paths, delimiter-bounded paths, or file URLs) with `./`, including when executing from subdirectories and across all chat providers.

## 2026-10-27

### Changes

- Auto-formatted AI Agent chat subjects according to commitlint rules (inferring missing conventional commit prefixes from repository file changes, stripping trailing full stops, and adjusting header casing and length limits).
- Added support for copying commit messages from OpenAI Codex session transcripts (`--codex` and `--codex-session`).
- Added support for copying commit messages from Claude Code session transcripts (`--claude` and `--claude-session`).
- Replaced references to the current repository path (such as `~/w/auto-commit/rust/`) with `./` in commit messages copied from AI Agent logs.
- Replaced absolute user file paths (`file:///Users/user/...`) with `~/...` when copying commit messages from AI Agent logs to prevent leaking local user names.

## 2026-10-25

### Changes

- Updated commit message generation to preserve relative file paths when creating, updating, or deleting files.
- Added automatic fallback to the deterministic, path-based auto commit message when copying logs from AI Agents fails.
- Added support for extracting commit messages from Antigravity's conversation log.
  - Added `agy` as an alias for `antigravity`.
