//! Command-line interface for `mm`.
//!
//! `mm` looks at staged changes (falling back to tracked worktree changes),
//! generates a Conventional Commit message, and commits. Use `--print` to only
//! show the message.

use std::path::{Path, PathBuf};

use crate::chat;
use crate::commitlint;
use crate::completions::Shell;
use crate::config;
use crate::constants::NO_LINES_MSG;
use crate::generate::{MessageFormat, generate_msg_with_policy};
use crate::git::{CommitOptions, Git};
use crate::policy::Policy;

/// What the user asked for on the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Completions(Shell),
    Run(Options),
}

/// Options for a normal run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    /// Stage everything first, including untracked files.
    pub add: bool,
    /// Open the editor before committing.
    pub edit: bool,
    /// Print the message and do not commit.
    pub print_only: bool,
    /// Print the message as JSON and do not commit; implies `print_only`.
    pub json: bool,
    /// Existing message to merge with the generated one, or to use as the chat
    /// subject.
    pub message: Option<String>,
    /// Copy the message from an OpenCode or Antigravity chat session.
    pub chat: bool,
    /// Force copying from a specific assistant instead of auto-detecting.
    pub agent: Option<chat::Agent>,
    /// Chat session or conversation ID to copy; implies `chat`.
    pub chat_session: Option<String>,
    /// Prompt to choose a recent session.
    pub pick_session: bool,
    /// Explicit commitlint configuration file.
    pub config: Option<PathBuf>,
    /// Never fall back to unstaged changes.
    pub staged_only: bool,
    /// Pass `--no-verify` to Git.
    pub no_verify: bool,
    /// Print diagnostics to stderr.
    pub verbose: bool,
}

/// Help text shown by `mm --help`.
pub const HELP: &str = "\
mm - commit with an automatically generated message

Usage:
  mm [options]

Long option names may be written without the leading `--`, so `mm codex -p`
is the same as `mm --codex --print`. Assistant names (opencode, oc, agy,
antigravity, claude, claudecode, cc, codex, devin, codeium, freebuff, codebuff,
qwen, cursor, continue, kilo, hn) select a chat source just like their flags.

By default, staged changes are used. If nothing is staged, all changes (including
untracked files) are automatically staged and committed. Set {\"autoAdd\": false}
in `mm.json` to disable auto-staging untracked files, or pass --staged.

A commitlint configuration is detected automatically (JSON, YAML, JavaScript,
TypeScript, or a `commitlint` field in package.json/package.yaml) and its type,
scope and length rules are applied to the generated message.

Messages follow Conventional Commits by default. Add `mm.json` with
{\"conventionalCommits\": false} to generate plain descriptions instead, or
{\"autoAdd\": false} to disable automatically staging all changes when none are staged.

Pass --chat to copy the title and last assistant message from the current
OpenCode, Antigravity, Claude Code, Codex, Devin, Freebuff, Qwen Code, Cursor,
Continue, or Kilo session instead; chat messages are not reshaped by commitlint.
If copying from chat fails, mm automatically falls back to auto commit message
generation. Use --chat-session <ID> to select a different session, --opencode to
copy from OpenCode, --agy to copy from Antigravity, --claude (or --claudecode) to
copy from Claude Code, --codex to copy from Codex, --devin to copy from Devin /
Codeium, --freebuff to copy from Freebuff / Codebuff, --qwen to copy from Qwen
Code, --cursor to copy from Cursor, --continue to copy from Continue, or --kilo
to copy from Kilo. Use --hn with --hn-input <FILE> to copy a message from a
custom harness. The file may be plain text, JSON, or JSONL. Claude Code, Codex,
Qwen Code, Cursor, Continue, and Kilo auto-detection copy only sessions whose
project path matches the current repository.

Options:
      --completions <SHELL> # Print a completion script for bash, zsh, or fish
  -a, --add # Stage all changes, including untracked files, first
  -e, --edit # Open the commit message in an editor before committing
  -p, --print # Print the generated message and exit without committing
      --json # Print the message as JSON and exit without committing
  -d, --dry-run # Alias for --print
  -m, --message <MSG> # Merge the generated description (or override a chat subject)
      --chat # Copy the chat title and last message (OpenCode, Antigravity, Claude Code, Codex, Devin, Freebuff, Qwen Code, Cursor, Continue, or Kilo)
      --chat-session <ID> # Use a specific session ID or transcript path (implies --chat)
      -os # Choose from the five most recent OpenCode sessions
      -o, --opencode, --oc # Copy the OpenCode session title and last message (implies --chat)
      --agy, --antigravity # Copy the Antigravity last log commit message (implies --chat)
      -as # Choose from the five most recent Antigravity sessions
      --agy-session <ID> # Use a specific Antigravity conversation (implies --agy)
      --claude, --claudecode, --cc # Copy the Claude Code last log commit message (implies --chat)
      --claude-session <ID> # Use a specific Claude Code session (implies --claude)
      --codex # Copy the Codex last log commit message (implies --chat)
      -cs # Choose from the five most recent Codex sessions
      --codex-session <ID> # Use a specific Codex session (implies --codex)
      --devin, --codeium # Copy the Devin / Codeium last log commit message (implies --chat)
      --devin-session <ID> # Use a specific Devin / Codeium session (implies --devin)
      --freebuff, --codebuff # Copy the Freebuff / Codebuff last log commit message (implies --chat)
      --freebuff-session <ID> # Use a specific Freebuff / Codebuff session (implies --freebuff)
      --qwen # Copy the Qwen Code last log commit message (implies --chat)
      --qwen-session <ID> # Use a specific Qwen Code session (implies --qwen)
      --cursor # Copy the Cursor last log commit message (implies --chat)
      --cursor-session <ID> # Use a specific Cursor session (implies --cursor)
      --continue # Copy the Continue last log commit message (implies --chat)
      --continue-session <ID> # Use a specific Continue session (implies --continue)
      --kilo # Copy the Kilo last log commit message (implies --chat)
      --kilo-session <ID> # Use a specific Kilo session (implies --kilo)
      --hn # Copy a message from a custom harness (implies --chat)
      --hn-input <FILE> # Read a plain-text, JSON, or JSONL message file (implies --hn)
  -c, --config <FILE> # Use this commitlint configuration instead of searching
  -s, --staged # Only use staged changes; never fall back to unstaged
      --no-verify # Bypass Git commit hooks
      --verbose # Show what the tool is doing on stderr
  -n, --no-edit # Accepted for compatibility; editing is off by default
  -h, --help # Show this help and exit
  -v, -V, --version # Show the version and exit

Examples:
  mm # Generate a message and commit
  mm --print # Show the message without committing
  mm --add # Include new files, then commit
  mm --chat --print # Preview the message copied from the current chat
  mm --opencode --print # Preview the message copied from OpenCode
  mm oc --print # Same as `mm --opencode --print`
  mm --agy --print # Preview the message copied from Antigravity's last log
  mm --claude --print # Preview the message copied from Claude Code's last log
  mm cc --print # Same as `mm --claude --print`
  mm claudecode --print # Same as `mm --claude --print`
  mm --codex --print # Preview the message copied from Codex's last log
  mm codex --print # Same as `mm --codex --print`
  mm --devin --print # Preview the message copied from Devin's last log
  mm --freebuff --print # Preview the message copied from Freebuff's last log
  mm --qwen --print # Preview the message copied from Qwen Code's last log
  mm --cursor --print # Preview the message copied from Cursor's last log
  mm --continue --print # Preview the message copied from Continue's last log
  mm --kilo --print # Preview the message copied from Kilo's last log
  mm hn --hn-input msg.txt --print # Preview a message from a custom harness
  mm -m 'JIRA-1: fix' # Keep the existing prefix/description
  mm --completions zsh > ~/.zfunc/_mm # Install zsh completions
";

/// Long option names that may be given without the leading `--`.
pub(crate) const BARE_OPTIONS: &[&str] = &[
    "completions",
    "add",
    "all",
    "edit",
    "print",
    "json",
    "dry-run",
    "no-commit",
    "message",
    "chat",
    "from-chat",
    "chat-session",
    "opencode",
    "oc",
    "agy",
    "antigravity",
    "agy-session",
    "claude",
    "claudecode",
    "cc",
    "claude-session",
    "codex",
    "codex-session",
    "devin",
    "codeium",
    "devin-session",
    "codeium-session",
    "freebuff",
    "codebuff",
    "freebuff-session",
    "codebuff-session",
    "qwen",
    "qwen-session",
    "cursor",
    "cursor-session",
    "continue",
    "continue-session",
    "kilo",
    "kilo-session",
    "hn",
    "hn-input",
    "config",
    "staged",
    "staged-only",
    "no-verify",
    "verbose",
    "no-edit",
    "help",
    "version",
];

/// Rewrite a bare word like `print` or `codex-session=abc` into its dashed
/// form when it names a known long option.
fn bare_option(arg: &str) -> Option<String> {
    let name = arg.split('=').next()?;
    BARE_OPTIONS.contains(&name).then(|| format!("--{arg}"))
}

/// Parse arguments into a command.
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut options = Options::default();
    let mut index = 0;

    while index < args.len() {
        let owned;
        let arg = match bare_option(args[index].as_str()) {
            Some(option) => {
                owned = option;
                owned.as_str()
            }
            None => args[index].as_str(),
        };

        match arg {
            "-h" | "--help" => return Ok(Command::Help),
            "-v" | "-V" | "--version" => return Ok(Command::Version),
            "--completions" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;

                return parse_shell(value).map(Command::Completions);
            }
            "-a" | "--add" | "--all" => options.add = true,
            "-e" | "--edit" => options.edit = true,
            "-n" | "--no-edit" => options.edit = false,
            "-p" | "--print" | "-d" | "--dry-run" | "--no-commit" => {
                options.print_only = true;
            }
            "--json" => {
                options.json = true;
                options.print_only = true;
            }
            "-c" | "--config" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                options.config = Some(PathBuf::from(value));
            }
            "-s" | "--staged" | "--staged-only" => options.staged_only = true,
            "--chat" | "--from-chat" => options.chat = true,
            "-o" | "--opencode" | "--oc" => select_agent(&mut options, chat::Agent::OpenCode),
            "-os" => {
                select_agent(&mut options, chat::Agent::OpenCode);
                options.pick_session = true;
            }
            "-as" => {
                select_agent(&mut options, chat::Agent::Antigravity);
                options.pick_session = true;
            }
            "-cs" => {
                select_agent(&mut options, chat::Agent::Codex);
                options.pick_session = true;
            }
            "--agy" | "--antigravity" => select_agent(&mut options, chat::Agent::Antigravity),
            "--agy-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Antigravity);
                options.chat_session = Some(value.clone());
            }
            "--claude" | "--claudecode" | "--cc" => select_agent(&mut options, chat::Agent::Claude),
            "--claude-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Claude);
                options.chat_session = Some(value.clone());
            }
            "--codex" => select_agent(&mut options, chat::Agent::Codex),
            "--codex-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Codex);
                options.chat_session = Some(value.clone());
            }
            "--devin" | "--codeium" => select_agent(&mut options, chat::Agent::Devin),
            "--devin-session" | "--codeium-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Devin);
                options.chat_session = Some(value.clone());
            }
            "--freebuff" | "--codebuff" => select_agent(&mut options, chat::Agent::Freebuff),
            "--freebuff-session" | "--codebuff-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Freebuff);
                options.chat_session = Some(value.clone());
            }
            "--qwen" => select_agent(&mut options, chat::Agent::Qwen),
            "--qwen-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Qwen);
                options.chat_session = Some(value.clone());
            }
            "--cursor" => select_agent(&mut options, chat::Agent::Cursor),
            "--cursor-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Cursor);
                options.chat_session = Some(value.clone());
            }
            "--continue" => select_agent(&mut options, chat::Agent::Continue),
            "--continue-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Continue);
                options.chat_session = Some(value.clone());
            }
            "--kilo" => select_agent(&mut options, chat::Agent::Kilo),
            "--kilo-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Kilo);
                options.chat_session = Some(value.clone());
            }
            "--hn" => select_agent(&mut options, chat::Agent::Harness),
            "--hn-input" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                select_agent(&mut options, chat::Agent::Harness);
                options.chat_session = Some(value.clone());
            }
            "--chat-session" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                options.chat = true;
                options.chat_session = Some(value.clone());
            }
            "--no-verify" => options.no_verify = true,
            "--verbose" => options.verbose = true,
            "-m" | "--message" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("`{arg}` requires a value"))?;
                options.message = Some(value.clone());
            }
            _ if arg.starts_with("--completions=") => {
                return parse_shell(&arg["--completions=".len()..]).map(Command::Completions);
            }
            _ if arg.starts_with("--message=") => {
                options.message = Some(arg["--message=".len()..].to_string());
            }
            _ if arg.starts_with("--config=") => {
                options.config = Some(PathBuf::from(&arg["--config=".len()..]));
            }
            _ if arg.starts_with("--agy-session=") => {
                select_agent(&mut options, chat::Agent::Antigravity);
                options.chat = true;
                options.chat_session = Some(arg["--agy-session=".len()..].to_string());
            }
            _ if arg.starts_with("--claudecode=") => {
                select_agent(&mut options, chat::Agent::Claude);
                options.chat = true;
            }
            _ if arg.starts_with("--claude-session=") => {
                select_agent(&mut options, chat::Agent::Claude);
                options.chat = true;
                options.chat_session = Some(arg["--claude-session=".len()..].to_string());
            }
            _ if arg.starts_with("--codex-session=") => {
                select_agent(&mut options, chat::Agent::Codex);
                options.chat = true;
                options.chat_session = Some(arg["--codex-session=".len()..].to_string());
            }
            _ if arg.starts_with("--devin-session=") => {
                select_agent(&mut options, chat::Agent::Devin);
                options.chat = true;
                options.chat_session = Some(arg["--devin-session=".len()..].to_string());
            }
            _ if arg.starts_with("--codeium-session=") => {
                select_agent(&mut options, chat::Agent::Devin);
                options.chat = true;
                options.chat_session = Some(arg["--codeium-session=".len()..].to_string());
            }
            _ if arg.starts_with("--freebuff-session=") => {
                select_agent(&mut options, chat::Agent::Freebuff);
                options.chat = true;
                options.chat_session = Some(arg["--freebuff-session=".len()..].to_string());
            }
            _ if arg.starts_with("--codebuff-session=") => {
                select_agent(&mut options, chat::Agent::Freebuff);
                options.chat = true;
                options.chat_session = Some(arg["--codebuff-session=".len()..].to_string());
            }
            _ if arg.starts_with("--qwen-session=") => {
                select_agent(&mut options, chat::Agent::Qwen);
                options.chat = true;
                options.chat_session = Some(arg["--qwen-session=".len()..].to_string());
            }
            _ if arg.starts_with("--cursor-session=") => {
                select_agent(&mut options, chat::Agent::Cursor);
                options.chat = true;
                options.chat_session = Some(arg["--cursor-session=".len()..].to_string());
            }
            _ if arg.starts_with("--continue-session=") => {
                select_agent(&mut options, chat::Agent::Continue);
                options.chat = true;
                options.chat_session = Some(arg["--continue-session=".len()..].to_string());
            }
            _ if arg.starts_with("--kilo-session=") => {
                select_agent(&mut options, chat::Agent::Kilo);
                options.chat = true;
                options.chat_session = Some(arg["--kilo-session=".len()..].to_string());
            }
            _ if arg.starts_with("--hn-input=") => {
                select_agent(&mut options, chat::Agent::Harness);
                options.chat_session = Some(arg["--hn-input=".len()..].to_string());
            }
            _ if arg.starts_with("--chat-session=") => {
                options.chat = true;
                options.chat_session = Some(arg["--chat-session=".len()..].to_string());
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown option `{arg}`\n\n{HELP}"));
            }
            _ => {
                return Err(format!("unexpected argument `{arg}`\n\n{HELP}"));
            }
        }

        index += 1;
    }

    Ok(Command::Run(options))
}

/// Parse the shell name accepted by `--completions`.
fn parse_shell(value: &str) -> Result<Shell, String> {
    Shell::parse(value).ok_or_else(|| {
        format!(
            "unsupported shell `{value}` (expected {})",
            Shell::NAMES.join(", ")
        )
    })
}

/// Force copying from a specific assistant chat source, enabling chat mode.
fn select_agent(options: &mut Options, agent: chat::Agent) {
    options.chat = true;
    options.agent = Some(agent);
}

/// Run the CLI and print any requested output.
///
/// Errors are returned as messages for `main` to print. This keeps the function
/// testable and avoids calling `process::exit` deep in the logic.
pub fn run(args: &[String]) -> Result<(), String> {
    match parse_args(args)? {
        Command::Help => {
            print!("{HELP}");
            Ok(())
        }
        Command::Version => {
            println!("mm {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Completions(shell) => {
            print!("{}", shell.script());
            Ok(())
        }
        Command::Run(options) => execute(&options),
    }
}

/// Generate the message and optionally commit it.
pub fn execute(options: &Options) -> Result<(), String> {
    let mut selected_options = options.clone();
    if selected_options.pick_session {
        use std::io::Write;
        let agent = selected_options.agent.ok_or("no agent selected")?;
        let sessions = if agent == chat::Agent::OpenCode {
            chat::recent_opencode_sessions()?
        } else {
            chat::recent_sessions(agent)
        };
        if sessions.is_empty() {
            return Err("no recent sessions found".to_string());
        }
        for (index, session) in sessions.iter().enumerate() {
            eprintln!("{}: {} [{}]", index + 1, session.label, session.id);
        }
        eprint!("Choose a session (1-{}): ", sessions.len());
        std::io::stderr()
            .flush()
            .map_err(|e| format!("could not display prompt: {e}"))?;
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|e| format!("could not read selection: {e}"))?;
        let index = input
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .filter(|&n| n < sessions.len())
            .ok_or("invalid session selection")?;
        let chosen = &sessions[index];
        // Validate before staging, and never silently commit a fallback for a chosen session.
        chat::load(
            Some(&chosen.path.to_string_lossy()),
            None,
            Some(agent),
            selected_options.verbose,
        )?;
        selected_options.chat_session = Some(chosen.path.to_string_lossy().into_owned());
    }
    if selected_options.agent == Some(chat::Agent::Harness)
        && selected_options.chat_session.is_none()
    {
        return Err("`mm hn` needs an input file: pass `--hn-input <FILE>`".to_string());
    }
    let options = &selected_options;
    let git = Git::discover(options.verbose)?;

    if options.verbose {
        eprintln!("[mm] repository: {}", git.root().display());
    }

    let directory = std::env::current_dir()
        .map_err(|error| format!("could not determine the current directory: {error}"))?;

    let settings = if options.chat {
        config::load(&directory).unwrap_or_default()
    } else {
        config::load(&directory)?
    };

    if options.add && !options.print_only {
        git.stage_all()?;
    }

    let mut changes = git.changes(options.staged_only)?;

    if !options.add
        && settings.auto_add
        && !options.staged_only
        && !options.print_only
        && !changes.staged
    {
        if options.verbose {
            eprintln!("[mm] auto add: no staged changes found; staging all changes");
        }
        git.stage_all()?;
        changes = git.changes(options.staged_only)?;
    }

    if changes.files.is_empty() {
        return Err(NO_LINES_MSG.to_string());
    }

    let diff_body = diff_body(&git, &changes);

    let message = if options.chat {
        let chat_result = chat::load(
            options.chat_session.as_deref(),
            Some(git.root()),
            options.agent,
            options.verbose,
        );

        match chat_result {
            Ok(chat) => {
                let policy = load_policy(options, &directory).unwrap_or_default();
                let initial_subject = options
                    .message
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .unwrap_or(&chat.subject);

                let formatted_header = if settings.conventional_commits {
                    crate::generate::format_chat_header(initial_subject, &changes.files, &policy)
                } else {
                    initial_subject.to_string()
                };

                let body = chat::sanitize_chat_body(&chat.body, Some(git.root()));
                let msg = if body.is_empty() {
                    formatted_header
                } else {
                    format!("{formatted_header}\n\n{body}")
                };
                let msg = chat::sanitize_current_path(&msg, Some(git.root()));

                if msg.is_empty() {
                    if options.verbose {
                        eprintln!(
                            "[mm] chat: message from session {} is empty; falling back to auto commit message",
                            chat.session_id
                        );
                    }
                    generate_auto_message(
                        options,
                        &directory,
                        &changes.files,
                        &settings,
                        &diff_body,
                    )?
                } else {
                    if options.verbose {
                        eprintln!(
                            "[mm] chat: session {} ({})",
                            chat.session_id,
                            match chat.subject_source {
                                chat::SubjectSource::Title => "using the session title",
                                chat::SubjectSource::LatestPrompt => {
                                    "no session title; using the latest user prompt"
                                }
                                chat::SubjectSource::LastMessage => {
                                    "no session title or user prompt; using the copied message"
                                }
                                chat::SubjectSource::Input => "using the input subject",
                            }
                        );
                    }
                    msg
                }
            }
            Err(error) => {
                if options.verbose {
                    eprintln!(
                        "[mm] chat: failed to copy log from AI Agent ({error}); falling back to auto commit message"
                    );
                }
                generate_auto_message(options, &directory, &changes.files, &settings, &diff_body)?
            }
        }
    } else {
        generate_auto_message(options, &directory, &changes.files, &settings, &diff_body)?
    };

    if message.is_empty() {
        return Err(NO_LINES_MSG.to_string());
    }

    if options.json {
        println!(
            "{}",
            crate::generate::message_json(&message, &changes.files)
        );
        return Ok(());
    }

    if options.print_only {
        println!("{message}");
        return Ok(());
    }

    if options.verbose {
        eprintln!("[mm] message: {message}");
    }

    git.commit(&CommitOptions {
        message: &message,
        pathspec: !changes.staged,
        edit: options.edit,
        no_verify: options.no_verify,
    })
}

/// Build the message body from the diff: text added to the README, then added
/// code comments.
///
/// The README text is only used when the root `README.md` was modified along
/// with other files, since it then usually explains the whole change.
fn diff_body(git: &Git, changes: &crate::git::Changes) -> String {
    const README: &str = "README.md";

    let readme_modified = changes
        .files
        .iter()
        .any(|change| change.x == 'M' && change.from == README);

    let readme = if readme_modified && changes.files.len() > 1 {
        git.diff_text(changes.staged, Some(README))
            .map(|diff| crate::git::extract_added_markdown(&diff))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let comments = git
        .diff_text(changes.staged, None)
        .map(|diff| crate::git::extract_diff_comments(&diff))
        .unwrap_or_default();

    [readme, comments]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Generate the deterministic, path-based commit message.
fn generate_auto_message(
    options: &Options,
    directory: &Path,
    files: &[crate::git::FileChange],
    settings: &config::Config,
    diff_body: &str,
) -> Result<String, String> {
    if options.verbose {
        match &settings.source {
            Some(source) => eprintln!(
                "[mm] config: {} (conventional commits: {})",
                source.display(),
                if settings.conventional_commits {
                    "enabled"
                } else {
                    "disabled"
                }
            ),
            None => eprintln!("[mm] config: none (conventional commits: enabled)"),
        }
    }

    let policy = load_policy(options, directory)?;
    let format = if settings.conventional_commits {
        MessageFormat::Conventional
    } else {
        MessageFormat::Plain
    };

    let mut message = generate_msg_with_policy(files, options.message.as_deref(), &policy, format)?;

    // Comments in a new project's files (such as `.gitignore` section headings)
    // say nothing about the commit, so an init message stays a single line.
    if !diff_body.is_empty() && crate::generate::project_init_desc(files).is_none() {
        message = format!("{message}\n\n{diff_body}");
    }

    Ok(message)
}

/// Read the project's commitlint configuration, reporting any warnings.
fn load_policy(options: &Options, directory: &Path) -> Result<Policy, String> {
    let config = commitlint::load(directory, options.config.as_deref())?;

    let Some(config) = config else {
        return Ok(Policy::default());
    };

    if options.verbose {
        eprintln!(
            "[mm] commitlint config: {} (loaded via {})",
            config.source.display(),
            config.via
        );
        if config.policy.is_empty() {
            eprintln!("[mm] no generation rules found in commitlint config");
        }
    }

    for warning in &config.warnings {
        eprintln!("warning: {warning}");
    }

    Ok(config.policy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_help_and_version() {
        assert_eq!(parse_args(&args(&["-h"])).unwrap(), Command::Help);
        assert_eq!(parse_args(&args(&["--help"])).unwrap(), Command::Help);
        assert_eq!(parse_args(&args(&["-v"])).unwrap(), Command::Version);
        assert_eq!(parse_args(&args(&["-V"])).unwrap(), Command::Version);
        assert_eq!(parse_args(&args(&["--version"])).unwrap(), Command::Version);
    }

    #[test]
    fn parses_no_arguments_as_default_run() {
        assert_eq!(parse_args(&[]).unwrap(), Command::Run(Options::default()));
    }

    #[test]
    fn parses_flags() {
        let command = parse_args(&args(&[
            "--add",
            "--edit",
            "--print",
            "--staged",
            "--no-verify",
            "--verbose",
        ]))
        .unwrap();

        assert_eq!(
            command,
            Command::Run(Options {
                add: true,
                edit: true,
                print_only: true,
                json: false,
                message: None,
                chat: false,
                agent: None,
                chat_session: None,
                pick_session: false,
                config: None,
                staged_only: true,
                no_verify: true,
                verbose: true,
            })
        );
    }

    #[test]
    fn parses_message_values() {
        let with_space = parse_args(&args(&["-m", "fix: words"])).unwrap();
        let with_equals = parse_args(&args(&["--message=fix: words"])).unwrap();

        assert_eq!(with_space, with_equals);
        assert_eq!(
            with_space,
            Command::Run(Options {
                message: Some("fix: words".to_string()),
                ..Options::default()
            })
        );
    }

    #[test]
    fn rejects_missing_message_value() {
        assert!(parse_args(&args(&["--message"])).is_err());
        assert!(parse_args(&args(&["--config"])).is_err());
    }

    #[test]
    fn parses_chat_flags() {
        assert_eq!(
            parse_args(&args(&["--chat"])).unwrap(),
            Command::Run(Options {
                chat: true,
                ..Options::default()
            })
        );

        for (flag, agent) in [
            ("-o", chat::Agent::OpenCode),
            ("--opencode", chat::Agent::OpenCode),
            ("--antigravity", chat::Agent::Antigravity),
            ("--agy", chat::Agent::Antigravity),
            ("--claude", chat::Agent::Claude),
            ("--claudecode", chat::Agent::Claude),
            ("--codex", chat::Agent::Codex),
            ("--devin", chat::Agent::Devin),
            ("--codeium", chat::Agent::Devin),
            ("--freebuff", chat::Agent::Freebuff),
            ("--codebuff", chat::Agent::Freebuff),
            ("--qwen", chat::Agent::Qwen),
            ("--cursor", chat::Agent::Cursor),
            ("--continue", chat::Agent::Continue),
            ("--kilo", chat::Agent::Kilo),
            ("--hn", chat::Agent::Harness),
        ] {
            assert_eq!(
                parse_args(&args(&[flag])).unwrap(),
                Command::Run(Options {
                    chat: true,
                    agent: Some(agent),
                    ..Options::default()
                })
            );
        }

        let with_space = parse_args(&args(&["--chat-session", "ses_test"])).unwrap();
        let with_equals = parse_args(&args(&["--chat-session=ses_test"])).unwrap();

        assert_eq!(with_space, with_equals);
        assert_eq!(
            with_space,
            Command::Run(Options {
                chat: true,
                chat_session: Some("ses_test".to_string()),
                ..Options::default()
            })
        );

        let agy_space = parse_args(&args(&["--agy-session", "conv_test"])).unwrap();
        let agy_equals = parse_args(&args(&["--agy-session=conv_test"])).unwrap();

        assert_eq!(agy_space, agy_equals);
        assert_eq!(
            agy_space,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Antigravity),
                chat_session: Some("conv_test".to_string()),
                ..Options::default()
            })
        );

        assert_eq!(
            parse_args(&args(&["--claude"])).unwrap(),
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Claude),
                ..Options::default()
            })
        );

        let claude_space = parse_args(&args(&["--claude-session", "claude_test"])).unwrap();
        let claude_equals = parse_args(&args(&["--claude-session=claude_test"])).unwrap();

        assert_eq!(claude_space, claude_equals);
        assert_eq!(
            claude_space,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Claude),
                chat_session: Some("claude_test".to_string()),
                ..Options::default()
            })
        );

        assert_eq!(
            parse_args(&args(&["--codex"])).unwrap(),
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Codex),
                ..Options::default()
            })
        );

        let codex_space = parse_args(&args(&["--codex-session", "codex_test"])).unwrap();
        let codex_equals = parse_args(&args(&["--codex-session=codex_test"])).unwrap();

        assert_eq!(codex_space, codex_equals);
        assert_eq!(
            codex_space,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Codex),
                chat_session: Some("codex_test".to_string()),
                ..Options::default()
            })
        );

        assert_eq!(
            parse_args(&args(&["--devin"])).unwrap(),
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Devin),
                ..Options::default()
            })
        );

        assert_eq!(
            parse_args(&args(&["--codeium"])).unwrap(),
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Devin),
                ..Options::default()
            })
        );

        let devin_space = parse_args(&args(&["--devin-session", "devin_test"])).unwrap();
        let devin_equals = parse_args(&args(&["--devin-session=devin_test"])).unwrap();
        assert_eq!(devin_space, devin_equals);
        assert_eq!(
            devin_space,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Devin),
                chat_session: Some("devin_test".to_string()),
                ..Options::default()
            })
        );

        let codeium_equals = parse_args(&args(&["--codeium-session=codeium_test"])).unwrap();
        assert_eq!(
            codeium_equals,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Devin),
                chat_session: Some("codeium_test".to_string()),
                ..Options::default()
            })
        );

        assert_eq!(
            parse_args(&args(&["--freebuff"])).unwrap(),
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Freebuff),
                ..Options::default()
            })
        );

        assert_eq!(
            parse_args(&args(&["--codebuff"])).unwrap(),
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Freebuff),
                ..Options::default()
            })
        );

        let freebuff_space = parse_args(&args(&["--freebuff-session", "freebuff_test"])).unwrap();
        let freebuff_equals = parse_args(&args(&["--freebuff-session=freebuff_test"])).unwrap();
        assert_eq!(freebuff_space, freebuff_equals);
        assert_eq!(
            freebuff_space,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Freebuff),
                chat_session: Some("freebuff_test".to_string()),
                ..Options::default()
            })
        );

        let codebuff_equals = parse_args(&args(&["--codebuff-session=codebuff_test"])).unwrap();
        assert_eq!(
            codebuff_equals,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Freebuff),
                chat_session: Some("codebuff_test".to_string()),
                ..Options::default()
            })
        );

        for (flag, agent) in [
            ("--qwen-session", chat::Agent::Qwen),
            ("--cursor-session", chat::Agent::Cursor),
            ("--continue-session", chat::Agent::Continue),
            ("--kilo-session", chat::Agent::Kilo),
        ] {
            let with_space = parse_args(&args(&[flag, "sess_test"])).unwrap();
            let with_equals = parse_args(&args(&[&format!("{flag}=sess_test")])).unwrap();
            assert_eq!(with_space, with_equals, "{flag}");
            assert_eq!(
                with_space,
                Command::Run(Options {
                    chat: true,
                    agent: Some(agent),
                    chat_session: Some("sess_test".to_string()),
                    ..Options::default()
                }),
                "{flag}"
            );
        }

        let harness_space = parse_args(&args(&["--hn-input", "msg.txt"])).unwrap();
        let harness_equals = parse_args(&args(&["--hn-input=msg.txt"])).unwrap();
        assert_eq!(harness_space, harness_equals);
        assert_eq!(
            harness_space,
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Harness),
                chat_session: Some("msg.txt".to_string()),
                ..Options::default()
            })
        );
    }

    #[test]
    fn parses_positional_agent_names() {
        for (name, agent) in [
            ("opencode", chat::Agent::OpenCode),
            ("oc", chat::Agent::OpenCode),
            ("agy", chat::Agent::Antigravity),
            ("antigravity", chat::Agent::Antigravity),
            ("claude", chat::Agent::Claude),
            ("claudecode", chat::Agent::Claude),
            ("cc", chat::Agent::Claude),
            ("codex", chat::Agent::Codex),
            ("devin", chat::Agent::Devin),
            ("codeium", chat::Agent::Devin),
            ("freebuff", chat::Agent::Freebuff),
            ("codebuff", chat::Agent::Freebuff),
            ("qwen", chat::Agent::Qwen),
            ("cursor", chat::Agent::Cursor),
            ("continue", chat::Agent::Continue),
            ("kilo", chat::Agent::Kilo),
            ("hn", chat::Agent::Harness),
        ] {
            assert_eq!(
                parse_args(&args(&[name])).unwrap(),
                Command::Run(Options {
                    chat: true,
                    agent: Some(agent),
                    ..Options::default()
                }),
                "{name}"
            );
        }

        assert_eq!(
            parse_args(&args(&["codex", "--print"])).unwrap(),
            Command::Run(Options {
                chat: true,
                agent: Some(chat::Agent::Codex),
                print_only: true,
                ..Options::default()
            })
        );
    }

    #[test]
    fn parses_bare_option_names() {
        assert_eq!(
            parse_args(&args(&["print"])).unwrap(),
            parse_args(&args(&["--print"])).unwrap()
        );
        assert_eq!(
            parse_args(&args(&["staged", "add", "verbose"])).unwrap(),
            parse_args(&args(&["--staged", "--add", "--verbose"])).unwrap()
        );
        assert_eq!(
            parse_args(&args(&["message", "fix: words"])).unwrap(),
            parse_args(&args(&["--message", "fix: words"])).unwrap()
        );
        assert_eq!(
            parse_args(&args(&["codex-session=codex_test"])).unwrap(),
            parse_args(&args(&["--codex-session=codex_test"])).unwrap()
        );
        assert_eq!(
            parse_args(&args(&["chat-session", "ses_test"])).unwrap(),
            parse_args(&args(&["--chat-session", "ses_test"])).unwrap()
        );
        assert_eq!(parse_args(&args(&["help"])).unwrap(), Command::Help);
        assert_eq!(
            parse_args(&args(&["json"])).unwrap(),
            parse_args(&args(&["--json"])).unwrap()
        );
        assert_eq!(
            parse_args(&args(&["--json"])).unwrap(),
            Command::Run(Options {
                json: true,
                print_only: true,
                ..Options::default()
            })
        );
        assert_eq!(parse_args(&args(&["version"])).unwrap(), Command::Version);
        assert_eq!(
            parse_args(&args(&["completions", "bash"])).unwrap(),
            Command::Completions(Shell::Bash)
        );
    }

    #[test]
    fn rejects_a_missing_chat_session() {
        assert!(parse_args(&args(&["--chat-session"])).is_err());
        assert!(parse_args(&args(&["--agy-session"])).is_err());
        assert!(parse_args(&args(&["--claude-session"])).is_err());
        assert!(parse_args(&args(&["--codex-session"])).is_err());
        assert!(parse_args(&args(&["--devin-session"])).is_err());
        assert!(parse_args(&args(&["--codeium-session"])).is_err());
        assert!(parse_args(&args(&["--freebuff-session"])).is_err());
        assert!(parse_args(&args(&["--codebuff-session"])).is_err());
        assert!(parse_args(&args(&["--qwen-session"])).is_err());
        assert!(parse_args(&args(&["--cursor-session"])).is_err());
        assert!(parse_args(&args(&["--continue-session"])).is_err());
        assert!(parse_args(&args(&["--kilo-session"])).is_err());
    }

    #[test]
    fn parses_config_paths() {
        let with_space = parse_args(&args(&["--config", "commitlint.config.js"])).unwrap();
        let with_equals = parse_args(&args(&["--config=commitlint.config.js"])).unwrap();

        assert_eq!(with_space, with_equals);
        assert_eq!(
            with_space,
            Command::Run(Options {
                config: Some(PathBuf::from("commitlint.config.js")),
                ..Options::default()
            })
        );
    }

    #[test]
    fn rejects_unknown_arguments() {
        assert!(parse_args(&args(&["--nope"])).is_err());
        assert!(parse_args(&args(&["commit"])).is_err());
    }

    #[test]
    fn parses_completions() {
        let by_space = parse_args(&args(&["--completions", "bash"])).unwrap();
        let by_equals = parse_args(&args(&["--completions=bash"])).unwrap();
        let zsh = parse_args(&args(&["--completions", "zsh"])).unwrap();
        let fish = parse_args(&args(&["--completions=fish"])).unwrap();

        assert_eq!(by_space, Command::Completions(Shell::Bash));
        assert_eq!(by_equals, by_space);
        assert_eq!(zsh, Command::Completions(Shell::Zsh));
        assert_eq!(fish, Command::Completions(Shell::Fish));
    }

    #[test]
    fn rejects_unsupported_completion_shells() {
        assert!(parse_args(&args(&["--completions"])).is_err());

        let error = parse_args(&args(&["--completions", "nushell"])).unwrap_err();
        assert!(error.contains("unsupported shell `nushell`"), "{error}");
        assert!(error.contains("bash, zsh, fish"), "{error}");
    }

    #[test]
    fn no_edit_keeps_editing_off() {
        assert_eq!(
            parse_args(&args(&["-n"])).unwrap(),
            Command::Run(Options::default())
        );
    }
}
