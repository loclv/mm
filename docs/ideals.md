# Ideals

`mm` is a small, fast, deterministic CLI. These are the ideals it is built
around. They are not marketing copy; they are the constraints that decide
whether a change is accepted.

## Core Ideals

1. Zero AI, zero network. Commit messages come from Git paths and local
   agent transcripts. No LLM calls, no HTTP, no tokens, no telemetry. If a
   feature needs the network, it does not belong in `mm`.
2. Deterministic output. The same repository state must produce the same
   message every time. No randomness, no time-based wording, no locale
   dependence.
3. One step, one commit. `mm` generates a message and commits in a single
   invocation. Preview (`--print`) never mutates the repository.
4. Paths are the source of truth. Type, scope and subject are derived from
   changed file paths, not from diff content (except the opt-in diff-comment
   body append).
5. Respect existing project rules. commitlint configs, `mm.json`, and Git
   hooks are honored; `mm` never silently overrides a project's policy.
6. Fast and dependency-light. The crate stays single-crate with minimal
   dependencies. Performance work targets real hot paths and is measured, not
   claimed.
7. Privacy by default. Local usernames and absolute paths are redacted from
   copied transcripts; nothing is sent anywhere.

## Non-Goals

- Replacing the user's editor or Git workflow (`--amend`, interactive pickers
  are conveniences, not the core).
- Becoming a general-purpose commit message AI.
- Supporting every possible agent format forever; providers are added when they
  are stable and parseable locally.
- Network-based features of any kind.

## Design Principles

- Hand-rolled CLI parsing. No clap; `parse_args` stays explicit and
  testable. New options touch `Options`, `parse_args`, `HELP`, and tests.
- Modules mirror the original TypeScript. `git.rs`, `paths.rs`,
  `conventional.rs`, etc. keep their responsibilities; do not blur them.
- **Errors are `Error: ...` on stderr; diagnostics are `[mm] ...` on stderr;
  the message is stdout.** This contract is asserted by integration tests.
- Staged wins. If anything is staged, only staged changes are used.
- Fallbacks are explicit. Chat mode falls back to path-based generation
  when transcript copying fails; unknown types fall back to `chore`.
- Config defaults are safe. `conventionalCommits` and `autoAdd` default to
  `true`; disabling them is opt-in.
- Markdown-aware heuristics. Comment/heading detection must not misclassify
  markdown (`#`) as code comments.

## Performance Ideals

- Parse NUL-separated Git output without per-file allocations where possible.
- Avoid spawning processes in hot paths; stream large transcripts line by line.
- Keep the release binary small and cross-platform (Linux x86_64/aarch64,
  macOS Intel/Apple Silicon, Windows).
- Measure before claiming a speedup; keep `./test.sh` green.

## Quality Bar

- `cargo fmt --check`, `clippy --all-targets -D warnings`, and `cargo test`
  must pass before any commit.
- Unit tests live beside the code; end-to-end tests exercise the real binary.
- New behavior gets tests when it is non-trivial or regression-prone.
- Docs (`docs/usage.md`, `docs/features.md`) stay in sync with `HELP`.

## Release Ideals

- Version bumps update `Cargo.toml`, `Cargo.lock`, `Formula/mm.rb`,
  `CHANGELOG.md`, and docs together.
- Tags are `release-vX.Y.Z`; releases publish cross-platform assets and
  `SHA256SUMS.txt`.
- crates.io publishing is optional; `cargo binstall --git` is the supported
  install form until a registry token exists.
- Homebrew tap updates may be manual until `HOMEBREW_TAP_TOKEN` is set.
