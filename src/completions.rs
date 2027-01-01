//! Shell completion scripts for `bash`, `zsh`, and `fish`.
//!
//! The argument parser in [`crate::cli`] is hand-written, so the completion
//! scripts list the options by hand as well. A unit test keeps them in sync
//! with [`crate::cli::HELP`].

/// A shell that `mm` can generate completions for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
}

impl Shell {
    /// Names accepted by `--completions`.
    pub const NAMES: [&'static str; 3] = ["bash", "zsh", "fish"];

    /// Parse a shell name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "bash" => Some(Shell::Bash),
            "zsh" => Some(Shell::Zsh),
            "fish" => Some(Shell::Fish),
            _ => None,
        }
    }

    /// Return the completion script for this shell.
    pub fn script(self) -> &'static str {
        match self {
            Shell::Bash => BASH,
            Shell::Zsh => ZSH,
            Shell::Fish => FISH,
        }
    }
}

const BASH: &str = r#"# bash completion for mm
# Install: mm --completions bash > ~/.local/share/bash-completion/completions/mm
#      or: mm --completions bash > /etc/bash_completion.d/mm

_mm() {
    local cur prev
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    case "$prev" in
        -m|--message|message)
            COMPREPLY=()
            return 0
            ;;
        -c|--config|config)
            COMPREPLY=( $(compgen -f -- "$cur") )
            return 0
            ;;
        --completions|completions)
            COMPREPLY=( $(compgen -W "bash zsh fish" -- "$cur") )
            return 0
            ;;
        --chat-session|--agy-session|--claude-session|--codex-session|--devin-session|--codeium-session|--freebuff-session|--codebuff-session|--qwen-session|--cursor-session|--continue-session|--kilo-session|--hn-input|chat-session|agy-session|claude-session|codex-session|devin-session|codeium-session|freebuff-session|codebuff-session|qwen-session|cursor-session|continue-session|kilo-session|hn-input)
            COMPREPLY=( $(compgen -f -- "$cur") )
            return 0
            ;;
    esac

    if [[ "$cur" == --config=* ]]; then
        COMPREPLY=( $(compgen -f -- "${cur#--config=}") )
        COMPREPLY=( "${COMPREPLY[@]/#/--config=}" )
        return 0
    fi

    local opts="\
-a --add -e --edit -p --print -d --dry-run -as -cs -os \
add all edit print json dry-run no-commit message chat from-chat chat-session \
opencode oc agy antigravity agy-session claude claudecode cc claude-session codex codex-session \
devin codeium devin-session codeium-session \
freebuff codebuff freebuff-session codebuff-session \
qwen qwen-session cursor cursor-session continue continue-session kilo kilo-session \
hn hn-input \
config staged staged-only no-verify verbose no-edit help version completions \
-m --message --chat --chat-session --json -o --opencode --oc --agy --antigravity --agy-session \
--claude --claudecode --cc --claude-session --codex --codex-session \
--devin --codeium --devin-session --codeium-session \
--freebuff --codebuff --freebuff-session --codebuff-session \
--qwen --qwen-session --cursor --cursor-session --continue --continue-session --kilo --kilo-session \
--hn --hn-input \
-c --config -s --staged --no-verify --verbose -n --no-edit \
--completions -h --help -v -V --version"

    COMPREPLY=( $(compgen -W "$opts" -- "$cur") )
}

complete -F _mm mm
"#;

const ZSH: &str = r#"#compdef mm

# zsh completion for mm
# Install: mkdir -p ~/.zfunc && mm --completions zsh > ~/.zfunc/_mm
# Then add `fpath+=~/.zfunc` before `compinit` in ~/.zshrc.

_mm() {
  _arguments -s -S \
    '(-a --add)'{-a,--add}'[Stage all changes, including untracked files]' \
    '(-e --edit)'{-e,--edit}'[Open the generated message in an editor]' \
    '(-p --print -d --dry-run)'{-p,--print}'[Print the message and exit without committing]' \
    '--json[Print the message as JSON and exit without committing]' \
    '(-p --print -d --dry-run)'{-d,--dry-run}'[Alias for --print]' \
    '(-m --message)'{-m,--message}'[Merge the description with an existing message]:message:' \
    '--chat[Copy the chat title and last assistant message]' \
    '--chat-session[Use a specific session ID or transcript path]:session:_files' \
    '(-o --opencode --oc)'{-o,--opencode,--oc}'[Copy the OpenCode session title and last message]' \
    '--agy[Copy the Antigravity last log commit message]' \
    '--antigravity[Copy the Antigravity last log commit message]' \
    '--agy-session[Use a specific Antigravity conversation]:conversation:_files' \
    {--claude,--claudecode,--cc}'[Copy the Claude Code last log commit message]' \
    '--claude-session[Use a specific Claude Code session]:session:_files' \
    '--codex[Copy the Codex last log commit message]' \
    '--codex-session[Use a specific Codex session]:session:_files' \
    '--devin[Copy the Devin / Codeium last log commit message]' \
    '--codeium[Copy the Devin / Codeium last log commit message]' \
    '--devin-session[Use a specific Devin / Codeium session]:session:_files' \
    '--codeium-session[Use a specific Devin / Codeium session]:session:_files' \
    '--freebuff[Copy the Freebuff / Codebuff last log commit message]' \
    '--codebuff[Copy the Freebuff / Codebuff last log commit message]' \
    '--freebuff-session[Use a specific Freebuff / Codebuff session]:session:_files' \
    '--codebuff-session[Use a specific Freebuff / Codebuff session]:session:_files' \
    '--qwen[Copy the Qwen Code last log commit message]' \
    '--qwen-session[Use a specific Qwen Code session]:session:_files' \
    '--cursor[Copy the Cursor last log commit message]' \
    '--cursor-session[Use a specific Cursor session]:session:_files' \
    '--continue[Copy the Continue last log commit message]' \
    '--continue-session[Use a specific Continue session]:session:_files' \
    '--kilo[Copy the Kilo last log commit message]' \
    '--kilo-session[Use a specific Kilo session]:session:_files' \
    '--hn[Copy a message from a custom harness]' \
    '--hn-input[Read the subject and body from a file]:file:_files' \
    '(-c --config)'{-c,--config}'[Use a specific commitlint config]:file:_files' \
    '(-s --staged)'{-s,--staged}'[Only use staged changes]' \
    '--no-verify[Bypass Git commit hooks]' \
    '--verbose[Print diagnostics to stderr]' \
    '(-n --no-edit)'{-n,--no-edit}'[Compatibility flag; editing is off by default]' \
    '--completions[Print a completion script]:shell:(bash zsh fish)' \
    '(-h --help)'{-h,--help}'[Show help and exit]' \
    '(-v -V --version)'{-v,-V,--version}'[Show the version and exit]' \
    '*:option:(add all edit print json dry-run no-commit message chat from-chat chat-session opencode oc agy antigravity agy-session claude claudecode cc claude-session codex codex-session devin codeium devin-session codeium-session freebuff codebuff freebuff-session codebuff-session qwen qwen-session cursor cursor-session continue continue-session kilo kilo-session hn hn-input config staged staged-only no-verify verbose no-edit help version completions)'
}

if [ "$funcstack[1]" = "_mm" ]; then
  _mm "$@"
else
  compdef _mm mm
fi
"#;

const FISH: &str = r#"# fish completion for mm
# Install: mm --completions fish > ~/.config/fish/completions/mm.fish

complete -c mm -s a -l add -d 'Stage all changes, including untracked files'
complete -c mm -s e -l edit -d 'Open the generated message in an editor'
complete -c mm -s p -l print -d 'Print the message and exit without committing'
complete -c mm -l json -d 'Print the message as JSON and exit without committing'
complete -c mm -s d -l dry-run -d 'Alias for --print'
complete -c mm -s m -l message -r -d 'Merge the description with an existing message'
complete -c mm -l chat -d 'Copy the chat title and last assistant message'
complete -c mm -l chat-session -r -F -d 'Use a specific session ID or transcript path'
complete -c mm -s o -l opencode -d 'Copy the OpenCode session title and last message'
complete -c mm -l oc -d 'Copy the OpenCode session title and last message'
complete -c mm -l agy -d 'Copy the Antigravity last log commit message'
complete -c mm -l antigravity -d 'Copy the Antigravity last log commit message'
complete -c mm -l agy-session -r -F -d 'Use a specific Antigravity conversation'
complete -c mm -l claude -d 'Copy the Claude Code last log commit message'
complete -c mm -l claudecode -d 'Copy the Claude Code last log commit message'
complete -c mm -l cc -d 'Copy the Claude Code last log commit message'
complete -c mm -l claude-session -r -F -d 'Use a specific Claude Code session'
complete -c mm -l codex -d 'Copy the Codex last log commit message'
complete -c mm -l codex-session -r -F -d 'Use a specific Codex session'
complete -c mm -l devin -d 'Copy the Devin / Codeium last log commit message'
complete -c mm -l codeium -d 'Copy the Devin / Codeium last log commit message'
complete -c mm -l devin-session -r -F -d 'Use a specific Devin / Codeium session'
complete -c mm -l codeium-session -r -F -d 'Use a specific Devin / Codeium session'
complete -c mm -l freebuff -d 'Copy the Freebuff / Codebuff last log commit message'
complete -c mm -l codebuff -d 'Copy the Freebuff / Codebuff last log commit message'
complete -c mm -l freebuff-session -r -F -d 'Use a specific Freebuff / Codebuff session'
complete -c mm -l codebuff-session -r -F -d 'Use a specific Freebuff / Codebuff session'
complete -c mm -l qwen -d 'Copy the Qwen Code last log commit message'
complete -c mm -l qwen-session -r -F -d 'Use a specific Qwen Code session'
complete -c mm -l cursor -d 'Copy the Cursor last log commit message'
complete -c mm -l cursor-session -r -F -d 'Use a specific Cursor session'
complete -c mm -l continue -d 'Copy the Continue last log commit message'
complete -c mm -l continue-session -r -F -d 'Use a specific Continue session'
complete -c mm -l kilo -d 'Copy the Kilo last log commit message'
complete -c mm -l kilo-session -r -F -d 'Use a specific Kilo session'
complete -c mm -l hn -d 'Copy a message from a custom harness'
complete -c mm -l hn-input -r -F -d 'Read the subject and body from a file'
complete -c mm -s c -l config -r -F -d 'Use a specific commitlint config'
complete -c mm -s s -l staged -d 'Only use staged changes'
complete -c mm -l no-verify -d 'Bypass Git commit hooks'
complete -c mm -l verbose -d 'Print diagnostics to stderr'
complete -c mm -s n -l no-edit -d 'Compatibility flag; editing is off by default'
complete -c mm -l completions -x -a 'bash zsh fish' -d 'Print a completion script'
complete -c mm -s h -l help -d 'Show help and exit'
complete -c mm -s v -l version -d 'Show the version and exit'
complete -c mm -s V -l version -d 'Show the version and exit'
complete -c mm -f -a 'add all edit print json dry-run no-commit message chat from-chat chat-session opencode oc agy antigravity agy-session claude claudecode cc claude-session codex codex-session devin codeium devin-session codeium-session freebuff codebuff freebuff-session codebuff-session qwen qwen-session cursor cursor-session continue continue-session kilo kilo-session hn hn-input config staged staged-only no-verify verbose no-edit help version completions' -d 'Long option without --'
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{BARE_OPTIONS, HELP};
    use std::collections::BTreeSet;

    #[test]
    fn parses_supported_shells() {
        assert_eq!(Shell::parse("bash"), Some(Shell::Bash));
        assert_eq!(Shell::parse("zsh"), Some(Shell::Zsh));
        assert_eq!(Shell::parse("fish"), Some(Shell::Fish));
        assert_eq!(Shell::parse("nushell"), None);
        assert_eq!(Shell::parse(""), None);
    }

    #[test]
    fn scripts_cover_every_documented_option() {
        let flags: BTreeSet<String> = HELP
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .filter(|token| token.starts_with("--") && token.len() > 2)
            .map(str::to_string)
            .collect();

        assert!(flags.contains("--completions"));

        for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
            let script = shell.script();

            for flag in &flags {
                let needle = match shell {
                    Shell::Fish => format!("-l {}", flag.trim_start_matches("--")),
                    _ => flag.clone(),
                };

                assert!(
                    script.contains(needle.as_str()),
                    "{shell:?} completions are missing {flag}"
                );
            }
        }
    }

    /// True when `needle` appears in `haystack` delimited by characters that
    /// cannot be part of an option name, so `add` does not match `--add`.
    fn contains_word(haystack: &str, needle: &str) -> bool {
        let is_name_char = |c: char| c.is_ascii_alphanumeric() || c == '-';
        haystack.match_indices(needle).any(|(index, _)| {
            let before = haystack[..index].chars().next_back();
            let after = haystack[index + needle.len()..].chars().next();
            !before.is_some_and(is_name_char) && !after.is_some_and(is_name_char)
        })
    }

    /// The part of each script that lists the bare (dashless) option names.
    fn bare_names_section(shell: Shell) -> &'static str {
        let script = shell.script();
        match shell {
            Shell::Bash => script
                .split("local opts=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .expect("bash opts list"),
            Shell::Zsh => script
                .split("*:option:(")
                .nth(1)
                .and_then(|rest| rest.split(')').next())
                .expect("zsh positional spec"),
            Shell::Fish => script
                .rsplit("-a '")
                .next()
                .and_then(|rest| rest.split('\'').next())
                .expect("fish bare names list"),
        }
    }

    #[test]
    fn scripts_offer_every_bare_option_name() {
        for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
            let section = bare_names_section(shell);
            for name in BARE_OPTIONS {
                assert!(
                    contains_word(section, name),
                    "{shell:?} completions are missing bare option `{name}`"
                );
            }
        }
    }

    #[test]
    fn scripts_register_with_their_shell() {
        assert!(BASH.contains("complete -F _mm mm"));
        assert!(ZSH.starts_with("#compdef mm"));
        assert!(FISH.contains("complete -c mm"));
    }
}
