//! Build the commit message from parsed file changes.
//!
//! This is the Rust equivalent of `prepareCommitMsg.ts`.

use crate::constants::AGGREGATE_MIN;
use crate::conventional::{Action, ConventionalType, get_convention_type, lookup_action};
use crate::git::FileChange;
use crate::message::{count_files_desc, named_files_desc, one_change};
use crate::policy::Policy;

/// Type used when the Conventional Commit type cannot be inferred.
const DEFAULT_TYPE: &str = "chore";

/// How a generated message should be formatted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageFormat {
    /// `type: description`, as required by Conventional Commits.
    Conventional,
    /// The description only, without a generated type.
    Plain,
}

/// A Conventional Commit prefix plus a description.
///
/// The prefix is a string rather than an enum so that custom types from a
/// commitlint configuration (for example `wip` or `deps`) can be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvCommitMsg {
    pub type_prefix: String,
    pub description: String,
}

/// Pieces recovered from an existing commit message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsgPieces {
    pub custom_prefix: String,
    pub type_prefix: String,
    pub description: String,
}

/// Join two strings with a space, ignoring empty or identical values.
pub fn join_with_space(first: &str, second: &str) -> String {
    let first = first.trim();
    let second = second.trim();

    if first == second {
        return first.to_string();
    }

    format!("{first} {second}").trim().to_string()
}

/// Join two strings with a colon and space.
pub fn join_with_colon(first: &str, second: &str) -> String {
    format!("{first}: {second}")
}

/// Pick the Conventional Commit type for one change.
pub fn prefix_from_change(change: &FileChange) -> Result<ConventionalType, String> {
    let action = lookup_action(change.x)?;

    Ok(get_convention_type(action, &change.from))
}

/// Generate the prefix and description for a single change.
pub fn msg_one(change: &FileChange) -> Result<ConvCommitMsg, String> {
    Ok(ConvCommitMsg {
        type_prefix: prefix_from_change(change)?.as_str().to_string(),
        description: one_change(change)?,
    })
}

/// Reduce several types to one.
///
/// - No items gives `Unknown`.
/// - Identical items keep that type.
/// - Any `build(deps)` wins over differing types, so a lockfile change is not
///   lost when `package.json` also changed.
/// - Everything else is `Unknown`.
pub fn collapse(types: &[ConventionalType]) -> ConventionalType {
    match types {
        [] => ConventionalType::Unknown,
        [first, rest @ ..] if rest.iter().all(|other| other == first) => *first,
        _ if types.contains(&ConventionalType::BuildDependencies) => {
            ConventionalType::BuildDependencies
        }
        _ => ConventionalType::Unknown,
    }
}

/// Whether a file path is a markdown file (.md or .markdown).
pub fn is_markdown_file(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

/// Whether a file change is for a markdown file.
pub fn is_markdown_change(change: &FileChange) -> bool {
    is_markdown_file(&change.from) && (change.to.is_empty() || is_markdown_file(&change.to))
}

/// Whether all file changes in the list are markdown files.
pub fn all_markdown_files(changes: &[FileChange]) -> bool {
    !changes.is_empty() && changes.iter().all(is_markdown_change)
}

/// Generate the prefix and description for a few named changes.
pub fn msg_named(changes: &[FileChange]) -> Result<ConvCommitMsg, String> {
    let types: Vec<ConventionalType> = changes
        .iter()
        .map(prefix_from_change)
        .collect::<Result<_, _>>()?;

    let type_prefix = if all_markdown_files(changes) {
        "docs".to_string()
    } else {
        collapse(&types).as_str().to_string()
    };

    Ok(ConvCommitMsg {
        type_prefix,
        description: named_files_desc(changes),
    })
}

/// Generate the description for many changes using counts.
///
/// The type is inferred by collapsing the types of all changes. It is left
/// empty when they differ or cannot be determined; the formatter supplies a
/// fallback when Conventional Commits is enabled.
pub fn msg_count(changes: &[FileChange]) -> ConvCommitMsg {
    let types: Vec<ConventionalType> = changes
        .iter()
        .map(|change| {
            lookup_action(change.x)
                .map(|action| get_convention_type(action, &change.from))
                .unwrap_or(ConventionalType::Unknown)
        })
        .collect();

    let type_prefix = if all_markdown_files(changes) {
        "docs".to_string()
    } else {
        collapse(&types).as_str().to_string()
    };

    ConvCommitMsg {
        type_prefix,
        description: count_files_desc(changes),
    }
}

/// Files which mark a new project, with the description to use.
///
/// Each inner list holds alternatives: at least one file of every list must be
/// created. A name matches at the repository root only, and so does `name.*`
/// with any extension, while `*.ext` matches that extension in any directory.
/// Specific kinds of project come before the general one.
const PROJECT_INITS: [(&[&[&str]], &str); 11] = [
    (
        &[&[".python-version"], &["pyproject.toml"]],
        "init python project",
    ),
    (
        &[&["go.mod"], &["go.sum", ".gitignore", "*.go"]],
        "init golang project",
    ),
    (
        // Gradle and Maven also build Kotlin and Scala, so require Java sources.
        &[
            &[
                "pom.xml",
                "build.gradle",
                "build.gradle.kts",
                "settings.gradle",
                "settings.gradle.kts",
            ],
            &["*.java"],
        ],
        "init java project",
    ),
    (&[&["Cargo.toml"], &["*.rs"]], "init rust project"),
    (&[&["composer.json"], &["*.php"]], "init php project"),
    (&[&["Gemfile"], &["*.rb"]], "init ruby project"),
    (
        &[
            &["package.json"],
            &[
                "index.html",
                "angular.json",
                "astro.config.*",
                "next.config.*",
                "nuxt.config.*",
                "svelte.config.*",
                "vite.config.*",
                "*.jsx",
                "*.tsx",
                "*.vue",
                "*.svelte",
                "*.astro",
            ],
        ],
        "init frontend project",
    ),
    // A static site without a package manager.
    (
        &[&["index.html"], &["*.css", "*.js"]],
        "init frontend project",
    ),
    (
        &[&["package.json"], &["bun.lock", "bun.lockb", "bunfig.toml"]],
        "init bun project",
    ),
    (
        &[
            &["package.json"],
            &[
                "package-lock.json",
                "yarn.lock",
                "pnpm-lock.yaml",
                ".nvmrc",
                ".node-version",
                ".gitignore",
            ],
        ],
        "init nodejs project",
    ),
    (&[&[".gitignore"], &["README.md"]], "init project"),
];

/// Describe the first files of a project, or `None` for any other changes.
///
/// Every change must create a file, and together they must satisfy an entry of
/// [`PROJECT_INITS`].
pub fn project_init_desc(changes: &[FileChange]) -> Option<&'static str> {
    if changes.iter().any(|change| change.x != 'A') {
        return None;
    }

    let creates = |pattern: &&str| {
        changes.iter().any(|change| {
            if let Some(extension) = pattern.strip_prefix('*') {
                change.from.ends_with(extension)
            } else if let Some(name) = pattern.strip_suffix('*') {
                change.from.starts_with(name)
            } else {
                change.from == *pattern
            }
        })
    };

    PROJECT_INITS
        .iter()
        .find(|(groups, _)| groups.iter().all(|files| files.iter().any(creates)))
        .map(|(_, description)| *description)
}

/// Files which declare dependencies, with the lock files that pin them.
const DEPENDENCY_FILES: [(&str, &[&str]); 7] = [
    (
        "package.json",
        &[
            "package-lock.json",
            "npm-shrinkwrap.json",
            "yarn.lock",
            "pnpm-lock.yaml",
            "bun.lock",
            "bun.lockb",
        ],
    ),
    ("Cargo.toml", &["Cargo.lock"]),
    ("go.mod", &["go.sum"]),
    ("pyproject.toml", &["uv.lock", "poetry.lock"]),
    ("Pipfile", &["Pipfile.lock"]),
    ("Gemfile", &["Gemfile.lock"]),
    ("composer.json", &["composer.lock"]),
];

/// Whether the changes only update dependencies.
///
/// Every change must update a file from [`DEPENDENCY_FILES`], including at
/// least one manifest together with its own lock file. A manifest alone often
/// changes for other reasons, such as scripts. Files may be in any directory,
/// so that workspaces are covered.
pub fn is_dependency_update(changes: &[FileChange]) -> bool {
    let names: Vec<&str> = changes
        .iter()
        .map(|change| change.from.rsplit('/').next().unwrap_or_default())
        .collect();

    let only_dependency_files = names.iter().all(|name| {
        DEPENDENCY_FILES
            .iter()
            .any(|(manifest, locks)| name == manifest || locks.contains(name))
    });
    let has_pair = DEPENDENCY_FILES.iter().any(|(manifest, locks)| {
        names.contains(manifest) && locks.iter().any(|lock| names.contains(lock))
    });

    changes.iter().all(|change| change.x == 'M') && only_dependency_files && has_pair
}

/// Describe one or more changes.
///
/// The first files of a project (see [`project_init_desc`]) and dependency
/// updates (see [`is_dependency_update`]) get a fixed message. Otherwise one
/// file is described in full, up to [`AGGREGATE_MIN`] files are named, and
/// larger sets are summarised by count.
pub fn msg_from_changes(changes: &[FileChange]) -> Result<ConvCommitMsg, String> {
    if let Some(description) = project_init_desc(changes) {
        return Ok(ConvCommitMsg {
            type_prefix: ConventionalType::Feat.as_str().to_string(),
            description: description.to_string(),
        });
    }

    if is_dependency_update(changes) {
        return Ok(ConvCommitMsg {
            type_prefix: ConventionalType::BuildDependencies.as_str().to_string(),
            description: "update dependencies".to_string(),
        });
    }

    match changes {
        [] => Ok(msg_count(changes)),
        [only] => msg_one(only),
        _ if changes.len() < AGGREGATE_MIN => msg_named(changes),
        _ => Ok(msg_count(changes)),
    }
}

/// Format a message as `type: description`, or just the description when the
/// type is unknown.
pub fn format_msg(message: &ConvCommitMsg) -> String {
    if message.type_prefix.is_empty() {
        return message.description.clone();
    }

    join_with_colon(&message.type_prefix, &message.description)
}

/// Split an existing commit message into its prefixes and description.
pub fn split_msg(message: &str) -> MsgPieces {
    let (prefixes, description) = match message.split_once(':') {
        Some((prefixes, description)) => (prefixes, description.trim()),
        None => ("", message.trim()),
    };

    let (custom_prefix, type_prefix) = match prefixes.rsplit_once(' ') {
        Some((custom, kind)) => (custom, kind),
        None => ("", prefixes),
    };

    MsgPieces {
        custom_prefix: custom_prefix.to_string(),
        type_prefix: type_prefix.to_string(),
        description: description.to_string(),
    }
}

/// Combine generated pieces with pieces from an existing message.
pub fn join_old_and_new(auto: &ConvCommitMsg, old: &MsgPieces) -> String {
    let type_prefix = if !old.type_prefix.is_empty() {
        old.type_prefix.clone()
    } else {
        auto.type_prefix.clone()
    };

    let description = join_with_space(&auto.description, &old.description);

    if type_prefix.is_empty() {
        return description;
    }

    let prefix = join_with_space(&old.custom_prefix, &type_prefix);

    join_with_colon(&prefix, &description)
}

/// Combine an existing message with the auto-generated values.
pub fn combine_old_and_new(auto_type: &str, auto_desc: &str, old_msg: &str) -> String {
    let auto = ConvCommitMsg {
        type_prefix: auto_type.to_string(),
        description: auto_desc.to_string(),
    };

    if old_msg.is_empty() {
        return format_msg(&auto);
    }

    join_old_and_new(&auto, &split_msg(old_msg))
}

/// Merge generated pieces with an existing message.
fn merge_message(auto: &ConvCommitMsg, old_msg: Option<&str>) -> String {
    match old_msg {
        Some(old) if !old.is_empty() => {
            combine_old_and_new(&auto.type_prefix, &auto.description, old)
        }
        _ => format_msg(auto),
    }
}

/// Apply the requested message format before commitlint rules are applied.
fn apply_format(message: &mut ConvCommitMsg, format: MessageFormat) {
    if message.description.is_empty() {
        return;
    }

    match format {
        MessageFormat::Conventional => {
            if message.type_prefix.is_empty() {
                message.type_prefix = DEFAULT_TYPE.to_string();
            }
        }
        MessageFormat::Plain => message.type_prefix.clear(),
    }
}

/// Generate a Conventional Commit message, optionally reusing an existing one.
///
/// An existing type prefix wins over the generated one, and any existing
/// description is kept after the generated description.
pub fn generate_msg(changes: &[FileChange], old_msg: Option<&str>) -> Result<String, String> {
    generate_msg_with_policy(
        changes,
        old_msg,
        &Policy::default(),
        MessageFormat::Conventional,
    )
}

/// Generate a message which follows a [`Policy`].
///
/// The format controls whether a Conventional Commit type is included. The
/// policy can restrict types and scopes, change their case, and limit the
/// header length. When a long named-file message does not fit, the generator
/// falls back to a shorter counted description before truncating anything.
pub fn generate_msg_with_policy(
    changes: &[FileChange],
    old_msg: Option<&str>,
    policy: &Policy,
    format: MessageFormat,
) -> Result<String, String> {
    let mut auto = msg_from_changes(changes)?;
    apply_format(&mut auto, format);
    policy.apply_to_type(&mut auto);

    let message = merge_message(&auto, old_msg);

    if policy.fits(&message) || changes.len() < 2 {
        return Ok(policy.fit(&message));
    }

    let mut counted = msg_count(changes);
    apply_format(&mut counted, format);
    policy.apply_to_type(&mut counted);

    let counted_message = merge_message(&counted, old_msg);

    Ok(policy.fit(&counted_message))
}

/// Describe the action of a change as a word, used by tests and hooks.
pub fn action_of(change: &FileChange) -> Result<Action, String> {
    lookup_action(change.x)
}

const STANDARD_CONVENTIONAL_TYPES: [&str; 11] = [
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

/// Format the subject start to follow conventional commit casing:
/// If the first word starts with an uppercase letter followed by lowercase
/// (e.g. `Add`, `Fix`, `Implement`), lowercase the initial character.
/// Acronyms (e.g. `CLI`, `API`, `JSON`) are preserved.
pub fn format_subject_start(subject: &str) -> String {
    let mut chars = subject.chars();
    let first = match chars.next() {
        Some(c) => c,
        None => return String::new(),
    };
    let second = chars.next();
    if first.is_ascii_uppercase() && second.is_some_and(|c| c.is_ascii_lowercase()) {
        let mut res = first.to_ascii_lowercase().to_string();
        if let Some(s) = second {
            res.push(s);
        }
        res.push_str(chars.as_str());
        res
    } else {
        subject.to_string()
    }
}

/// Check if a header string already has a valid Conventional Commit prefix
/// (such as `feat: ...`, `fix(cli): ...`, or `chore!: ...`).
pub fn has_conventional_prefix(header: &str, policy: &Policy) -> bool {
    let Some((prefix, _)) = header.split_once(": ") else {
        return false;
    };

    let prefix = prefix.trim();
    let (type_part, scope) = crate::policy::split_type_scope(prefix);

    if type_part.is_empty() {
        return false;
    }

    if !type_part
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return false;
    }

    if let Some(s) = scope
        && (s.is_empty()
            || !s
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '/' || c == '.'))
    {
        return false;
    }

    let type_lower = type_part.to_ascii_lowercase();

    if let Some(allowed) = &policy.types {
        allowed.iter().any(|t| t.eq_ignore_ascii_case(&type_lower))
    } else {
        STANDARD_CONVENTIONAL_TYPES.contains(&type_lower.as_str())
    }
}

/// Infer the Conventional Commit type/scope prefix from file changes and policy.
pub fn infer_type_prefix(changes: &[FileChange], policy: &Policy) -> String {
    let mut auto = msg_from_changes(changes).unwrap_or_else(|_| msg_count(changes));

    if all_markdown_files(changes) {
        auto.type_prefix = "docs".to_string();
    } else if auto.type_prefix.is_empty() {
        let types: Vec<ConventionalType> = changes
            .iter()
            .filter_map(|c| {
                lookup_action(c.x)
                    .map(|action| get_convention_type(action, &c.from))
                    .ok()
            })
            .collect();

        let primary = if types.contains(&ConventionalType::Feat) {
            ConventionalType::Feat
        } else if types.contains(&ConventionalType::Fix) {
            ConventionalType::Fix
        } else if types.contains(&ConventionalType::Refactor) {
            ConventionalType::Refactor
        } else if types.contains(&ConventionalType::Docs) {
            ConventionalType::Docs
        } else if types.contains(&ConventionalType::Test) {
            ConventionalType::Test
        } else if types.contains(&ConventionalType::BuildDependencies) {
            ConventionalType::BuildDependencies
        } else {
            ConventionalType::Chore
        };

        auto.type_prefix = primary.as_str().to_string();
    }

    policy.apply_to_type(&mut auto);

    if auto.type_prefix.is_empty() {
        policy
            .fallback_type()
            .unwrap_or_else(|| "chore".to_string())
    } else {
        auto.type_prefix
    }
}

/// Check if the text includes keywords indicating a new feature:
/// "add", "create", "implement" (and their grammatical variants).
pub fn includes_feat_keyword(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    for token in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
        if token.is_empty() {
            continue;
        }
        if token == "add"
            || (token.starts_with("add")
                && !token.starts_with("address")
                && !token.starts_with("addict")
                && !token.starts_with("adder"))
        {
            return true;
        }
        if token.starts_with("creat") {
            return true;
        }
        if token.starts_with("implement") {
            return true;
        }
    }
    false
}

/// Infer the Conventional Commit type/scope prefix for a chat message.
///
/// When all changed files are markdown files, the prefix is "docs".
/// Otherwise, when the chat subject/message includes "add", "create", or "implement",
/// the prefix is "feat". Otherwise, it falls back to inferring the type from
/// the changed files.
pub fn infer_chat_type_prefix(subject: &str, changes: &[FileChange], policy: &Policy) -> String {
    if all_markdown_files(changes) {
        let mut auto = ConvCommitMsg {
            type_prefix: "docs".to_string(),
            description: String::new(),
        };
        policy.apply_to_type(&mut auto);
        if !auto.type_prefix.is_empty() {
            return auto.type_prefix;
        }
    }

    if includes_feat_keyword(subject) {
        let mut auto = ConvCommitMsg {
            type_prefix: "feat".to_string(),
            description: String::new(),
        };
        policy.apply_to_type(&mut auto);
        if !auto.type_prefix.is_empty() {
            return auto.type_prefix;
        }
    }

    infer_type_prefix(changes, policy)
}

/// Format a chat subject to follow Conventional Commit policy when required.
pub fn format_chat_header(subject: &str, changes: &[FileChange], policy: &Policy) -> String {
    if policy.is_empty() {
        return subject.to_string();
    }

    let header = if has_conventional_prefix(subject, policy) {
        subject.to_string()
    } else {
        let prefix = infer_chat_type_prefix(subject, changes, policy);
        let formatted = format_subject_start(subject);
        format!("{prefix}: {formatted}")
    };

    policy.fit(&header)
}

/// Split a Conventional Commit header into `(type, scope, subject)`.
///
/// Returns `(None, None, header)` when the header has no `type:` or
/// `type(scope):` prefix, which is the case for plain (non-conventional)
/// messages.
fn split_header(header: &str) -> (Option<String>, Option<String>, String) {
    let Some((prefix, rest)) = header.split_once(": ") else {
        return (None, None, header.to_string());
    };
    let prefix = prefix.strip_suffix('!').unwrap_or(prefix);

    let (name, scope) = match prefix.split_once('(') {
        Some((name, scope)) => {
            let Some(scope) = scope.strip_suffix(')') else {
                return (None, None, header.to_string());
            };
            if scope.is_empty() || scope.contains(['(', ')']) {
                return (None, None, header.to_string());
            }
            (name, Some(scope.to_string()))
        }
        None => (prefix, None),
    };

    // Conventional types are lowercase; rejecting anything else keeps plain
    // messages such as `Note: remember this` from being misparsed.
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '!' | '/'))
    {
        return (None, None, header.to_string());
    }

    (Some(name.to_string()), scope, rest.to_string())
}

/// Serialize a generated message and its changed paths as JSON for
/// machine-readable output (`--json`).
pub fn message_json(message: &str, files: &[FileChange]) -> String {
    let (header, body) = message.split_once("\n\n").unwrap_or((message, ""));
    let (ty, scope, subject) = split_header(header);
    let paths: Vec<&str> = files
        .iter()
        .map(|change| {
            if change.to.is_empty() {
                change.from.as_ref()
            } else {
                change.to.as_ref()
            }
        })
        .collect();

    serde_json::json!({
        "type": ty,
        "scope": scope,
        "subject": subject,
        "body": body,
        "files": paths,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::FileChange;

    fn change(x: char, from: &str, to: &str) -> FileChange<'static> {
        FileChange::new(x, from.to_string(), to.to_string())
    }

    fn single(x: char, path: &str) -> String {
        generate_msg(&[change(x, path, "")], None).unwrap()
    }

    fn plain(changes: &[FileChange], old_msg: Option<&str>) -> String {
        generate_msg_with_policy(changes, old_msg, &Policy::default(), MessageFormat::Plain)
            .unwrap()
    }

    #[test]
    fn joins_strings() {
        assert_eq!(join_with_space("abc", "def"), "abc def");
        assert_eq!(join_with_space(" abc", "def "), "abc def");
        assert_eq!(join_with_space("abc", ""), "abc");
        assert_eq!(join_with_space("", "abc def"), "abc def");
        assert_eq!(join_with_space("abc def", " abc def "), "abc def");
        assert_eq!(join_with_colon("feat", "add thing"), "feat: add thing");
    }

    #[test]
    fn collapses_types() {
        assert_eq!(collapse(&[]), ConventionalType::Unknown);
        assert_eq!(collapse(&[ConventionalType::Feat]), ConventionalType::Feat);
        assert_eq!(
            collapse(&[ConventionalType::Feat, ConventionalType::Feat]),
            ConventionalType::Feat
        );
        assert_eq!(
            collapse(&[ConventionalType::Feat, ConventionalType::Docs]),
            ConventionalType::Unknown
        );
        assert_eq!(
            collapse(&[ConventionalType::Feat, ConventionalType::BuildDependencies,]),
            ConventionalType::BuildDependencies
        );
        assert_eq!(
            collapse(&[ConventionalType::Docs, ConventionalType::BuildDependencies]),
            ConventionalType::BuildDependencies
        );
    }

    #[test]
    fn formats_one_change() {
        assert_eq!(single('A', "foo.txt"), "feat: create foo.txt");
        assert_eq!(single('A', "docs/dev.md"), "docs: create docs/dev.md");
        assert_eq!(single('M', "src/main.rs"), "chore: update src/main.rs");
        assert_eq!(single('M', "foo.txt"), "chore: update foo.txt");
        assert_eq!(single('M', "README.md"), "docs: update README.md");
        assert_eq!(single('D', "foo.txt"), "chore: delete foo.txt");
        assert_eq!(
            single('A', "package-lock.json"),
            "build(deps): create package-lock.json"
        );
    }

    #[test]
    fn formats_two_changes() {
        let changes = [
            change('M', "src/main.rs", ""),
            change('M', "src/lib.rs", ""),
        ];

        assert_eq!(
            generate_msg(&changes, None).unwrap(),
            "chore: update src/main.rs and src/lib.rs"
        );
    }

    #[test]
    fn formats_mixed_actions_with_file_names() {
        let changes = [
            change('M', "src/main.rs", ""),
            change('A', "src/new.rs", ""),
        ];

        assert_eq!(
            generate_msg(&changes, None).unwrap(),
            "chore: update src/main.rs and create src/new.rs"
        );
    }

    #[test]
    fn counts_five_or_more_files() {
        let changes: Vec<FileChange> = (0..5)
            .map(|index| change('M', &format!("src/file{index}.rs"), ""))
            .collect();

        assert_eq!(
            generate_msg(&changes, None).unwrap(),
            "chore: update 5 files, path: src/file0.rs..."
        );
    }

    #[test]
    fn infers_a_type_for_counted_messages() {
        let created: Vec<FileChange> = (0..5)
            .map(|index| change('A', &format!("src/file{index}.rs"), ""))
            .collect();
        let docs: Vec<FileChange> = (0..5)
            .map(|index| change('M', &format!("docs/doc{index}.md"), ""))
            .collect();

        assert_eq!(
            generate_msg(&created, None).unwrap(),
            "feat: create 5 files, path: src/file0.rs..."
        );
        assert_eq!(
            generate_msg(&docs, None).unwrap(),
            "docs: update 5 files, path: docs/doc0.md..."
        );
    }

    #[test]
    fn formats_the_first_files_of_a_project() {
        let minimal = [change('A', ".gitignore", ""), change('A', "README.md", "")];
        let full: Vec<FileChange> = [
            ".gitignore",
            "Cargo.lock",
            "README.md",
            "package-lock.json",
            "src/lib.rs",
            "src/main.rs",
        ]
        .iter()
        .map(|path| change('A', path, ""))
        .collect();

        assert_eq!(generate_msg(&minimal, None).unwrap(), "feat: init project");
        assert_eq!(generate_msg(&full, None).unwrap(), "feat: init project");
        assert_eq!(plain(&full, None), "init project");
        assert_eq!(
            generate_msg(&full, Some("chore: for demo")).unwrap(),
            "chore: init project for demo"
        );
    }

    #[test]
    fn detects_project_init_only_for_new_root_files() {
        let added = |paths: &[&str]| -> Vec<FileChange<'static>> {
            paths.iter().map(|path| change('A', path, "")).collect()
        };

        let general = added(&[".gitignore", "README.md"]);
        assert_eq!(project_init_desc(&general), Some("init project"));

        for paths in [
            &[][..],
            &["README.md", "src/main.rs"],
            &[".gitignore", "src/main.rs"],
            &["app/.gitignore", "app/README.md"],
            &["pyproject.toml", "src/main.py"],
            &[".python-version", "src/main.py"],
            &["app/.python-version", "app/pyproject.toml"],
            &["package.json", "src/index.js"],
            &["package-lock.json", ".nvmrc"],
            &["bun.lock", "bunfig.toml"],
            &["app/package.json", "app/package-lock.json"],
            &["app/package.json", "app/bun.lock"],
            &["go.mod", "LICENSE"],
            &["go.sum", "main.go"],
            &["svc/go.mod", "svc/main.go"],
            &["build.gradle.kts", "src/main/kotlin/Main.kt"],
            &["pom.xml", "src/main/resources/app.properties"],
            &["src/main/java/Main.java", "src/main/java/Other.java"],
            &["app/pom.xml", "app/src/main/java/Main.java"],
            &["Cargo.toml", "Cargo.lock"],
            &["crates/a/Cargo.toml", "crates/a/src/lib.rs"],
            &["composer.json", "composer.lock"],
            &["Gemfile", "Gemfile.lock"],
            &["index.html", "LICENSE"],
            &["docs/index.html", "docs/style.css"],
            &["src/App.tsx", "vite.config.ts"],
            &["web/package.json", "web/vite.config.ts"],
        ] {
            assert_eq!(project_init_desc(&added(paths)), None, "{paths:?}");
        }

        for mut mixed in [general, added(&[".python-version", "pyproject.toml"])] {
            mixed.push(change('M', "src/main.rs", ""));
            assert_eq!(project_init_desc(&mixed), None);
        }
    }

    #[test]
    fn formats_the_first_files_of_a_python_project() {
        let minimal = [
            change('A', ".python-version", ""),
            change('A', "pyproject.toml", ""),
        ];
        let full: Vec<FileChange> = [
            ".gitignore",
            ".python-version",
            "README.md",
            "main.py",
            "pyproject.toml",
            "uv.lock",
        ]
        .iter()
        .map(|path| change('A', path, ""))
        .collect();

        for changes in [&minimal[..], &full] {
            assert_eq!(
                generate_msg(changes, None).unwrap(),
                "feat: init python project"
            );
            assert_eq!(plain(changes, None), "init python project");
        }
    }

    #[test]
    fn formats_the_first_files_of_javascript_projects() {
        let message = |paths: &[&str]| {
            let changes: Vec<FileChange> = paths.iter().map(|path| change('A', path, "")).collect();
            generate_msg(&changes, None).unwrap()
        };

        for companion in [
            "package-lock.json",
            "yarn.lock",
            "pnpm-lock.yaml",
            ".nvmrc",
            ".node-version",
            ".gitignore",
        ] {
            assert_eq!(
                message(&[companion, "package.json"]),
                "feat: init nodejs project",
                "{companion}"
            );
        }
        for companion in ["bun.lock", "bun.lockb", "bunfig.toml"] {
            assert_eq!(
                message(&[companion, "package.json"]),
                "feat: init bun project",
                "{companion}"
            );
        }

        // The specific kind wins over the general message, and Bun over Node.js.
        assert_eq!(
            message(&[".gitignore", "README.md", "index.js", "package.json"]),
            "feat: init nodejs project"
        );
        assert_eq!(
            message(&[
                ".gitignore",
                "README.md",
                "bun.lock",
                "index.ts",
                "package.json",
                "tsconfig.json",
            ]),
            "feat: init bun project"
        );
    }

    #[test]
    fn formats_the_first_files_of_go_and_java_projects() {
        let message = |paths: &[&str]| {
            let changes: Vec<FileChange> = paths.iter().map(|path| change('A', path, "")).collect();
            generate_msg(&changes, None).unwrap()
        };

        for companion in ["go.sum", ".gitignore", "main.go", "cmd/app/main.go"] {
            assert_eq!(
                message(&[companion, "go.mod"]),
                "feat: init golang project",
                "{companion}"
            );
        }
        for build_file in [
            "pom.xml",
            "build.gradle",
            "build.gradle.kts",
            "settings.gradle",
            "settings.gradle.kts",
        ] {
            assert_eq!(
                message(&[build_file, "src/main/java/demo/Main.java"]),
                "feat: init java project",
                "{build_file}"
            );
        }

        // Both win over the general message and over JavaScript tooling.
        let shared = [".gitignore", "README.md", "package.json"];
        assert_eq!(
            message(&[&shared[..], &["go.mod", "main.go"]].concat()),
            "feat: init golang project"
        );
        assert_eq!(
            message(&[&shared[..], &["pom.xml", "src/main/java/Main.java"]].concat()),
            "feat: init java project"
        );
    }

    #[test]
    fn formats_the_first_files_of_a_frontend_project() {
        let message = |paths: &[&str]| {
            let changes: Vec<FileChange> = paths.iter().map(|path| change('A', path, "")).collect();
            generate_msg(&changes, None).unwrap()
        };

        for companion in [
            "index.html",
            "angular.json",
            "astro.config.mjs",
            "next.config.ts",
            "nuxt.config.ts",
            "svelte.config.js",
            "vite.config.js",
            "src/App.jsx",
            "src/App.tsx",
            "src/App.vue",
            "src/App.svelte",
            "src/pages/index.astro",
        ] {
            assert_eq!(
                message(&[companion, "package.json"]),
                "feat: init frontend project",
                "{companion}"
            );
        }
        for asset in ["style.css", "js/app.js"] {
            assert_eq!(
                message(&["index.html", asset]),
                "feat: init frontend project",
                "{asset}"
            );
        }

        // Frontend wins over the package manager, but not over a backend.
        let shared = [".gitignore", "README.md", "package.json", "src/App.tsx"];
        for lockfile in ["package-lock.json", "bun.lock"] {
            assert_eq!(
                message(&[&shared[..], &[lockfile]].concat()),
                "feat: init frontend project",
                "{lockfile}"
            );
        }
        assert_eq!(
            message(&[&shared[..], &["go.mod", "main.go"]].concat()),
            "feat: init golang project"
        );
    }

    #[test]
    fn formats_javascript_dependency_updates() {
        let updated = |paths: &[&str]| -> Vec<FileChange<'static>> {
            paths.iter().map(|path| change('M', path, "")).collect()
        };

        for lockfile in DEPENDENCY_FILES[0].1 {
            let changes = updated(&[lockfile, "package.json"]);
            assert_eq!(
                generate_msg(&changes, None).unwrap(),
                "build(deps): update dependencies",
                "{lockfile}"
            );
            assert_eq!(plain(&changes, None), "update dependencies");
        }

        let workspace = updated(&[
            "apps/api/package.json",
            "apps/web/package.json",
            "package.json",
            "packages/ui/package.json",
            "pnpm-lock.yaml",
        ]);
        assert_eq!(
            generate_msg(&workspace, None).unwrap(),
            "build(deps): update dependencies"
        );

        // One kind of file alone keeps its name in the message.
        assert_eq!(single('M', "package.json"), "build: update package.json");
        assert_eq!(single('M', "bun.lock"), "build(deps): update bun.lock");

        assert!(!is_dependency_update(&[]));
        assert!(!is_dependency_update(&updated(&[
            "package.json",
            "src/index.js",
            "yarn.lock",
        ])));
        assert!(!is_dependency_update(&[
            change('M', "package.json", ""),
            change('D', "yarn.lock", ""),
        ]));
        assert!(!is_dependency_update(&[
            change('A', "bun.lock", ""),
            change('M', "package.json", ""),
        ]));
    }

    #[test]
    fn formats_dependency_updates_for_other_languages() {
        let updated = |paths: &[&str]| -> Vec<FileChange<'static>> {
            paths.iter().map(|path| change('M', path, "")).collect()
        };

        for paths in [
            &["Cargo.lock", "Cargo.toml"][..],
            &["go.mod", "go.sum"],
            &["pyproject.toml", "uv.lock"],
            &["poetry.lock", "pyproject.toml"],
            &["Pipfile", "Pipfile.lock"],
            &["Gemfile", "Gemfile.lock"],
            &["composer.json", "composer.lock"],
            &["api/go.mod", "api/go.sum", "web/package.json"],
        ] {
            assert_eq!(
                generate_msg(&updated(paths), None).unwrap(),
                "build(deps): update dependencies",
                "{paths:?}"
            );
        }

        for paths in [
            &["Cargo.toml"][..],
            &["Cargo.lock"],
            // A manifest with the lock file of another language.
            &["Cargo.toml", "go.sum"],
            &["Cargo.lock", "Cargo.toml", "src/main.rs"],
            &["Cargo.toml", "crates/a/Cargo.toml"],
        ] {
            assert!(!is_dependency_update(&updated(paths)), "{paths:?}");
        }
    }

    #[test]
    fn formats_the_first_files_of_rust_php_and_ruby_projects() {
        for (manifest, source, expected) in [
            ("Cargo.toml", "src/main.rs", "feat: init rust project"),
            (
                "composer.json",
                "public/index.php",
                "feat: init php project",
            ),
            ("Gemfile", "lib/demo.rb", "feat: init ruby project"),
        ] {
            let minimal = [change('A', manifest, ""), change('A', source, "")];
            assert_eq!(generate_msg(&minimal, None).unwrap(), expected);

            // A web UI and the general files do not change the message.
            let full: Vec<FileChange> = [
                ".gitignore",
                "README.md",
                manifest,
                "package.json",
                source,
                "vite.config.js",
            ]
            .iter()
            .map(|path| change('A', path, ""))
            .collect();
            assert_eq!(generate_msg(&full, None).unwrap(), expected);
        }
    }

    #[test]
    fn formats_plain_messages_without_a_type() {
        assert_eq!(plain(&[change('A', "foo.txt", "")], None), "create foo.txt");
        assert_eq!(plain(&[change('M', "foo.txt", "")], None), "update foo.txt");
        assert_eq!(
            plain(&[change('M', "README.md", "")], None),
            "update README.md"
        );
    }

    #[test]
    fn keeps_an_explicit_prefix_in_plain_mode() {
        assert_eq!(
            plain(&[change('M', "foo.txt", "")], Some("fix: rebuild cache")),
            "fix: update foo.txt rebuild cache"
        );
    }

    #[test]
    fn handles_renames() {
        assert_eq!(
            generate_msg(&[change('R', "src/a.rs", "src/b.rs")], None).unwrap(),
            "chore: rename a.rs to b.rs"
        );
    }

    #[test]
    fn splits_existing_messages() {
        assert_eq!(
            split_msg("feat: add thing"),
            MsgPieces {
                custom_prefix: String::new(),
                type_prefix: "feat".to_string(),
                description: "add thing".to_string(),
            }
        );
        assert_eq!(
            split_msg("JIRA-1 feat: add thing"),
            MsgPieces {
                custom_prefix: "JIRA-1".to_string(),
                type_prefix: "feat".to_string(),
                description: "add thing".to_string(),
            }
        );
        assert_eq!(
            split_msg("just a description"),
            MsgPieces {
                custom_prefix: String::new(),
                type_prefix: String::new(),
                description: "just a description".to_string(),
            }
        );
        assert_eq!(
            split_msg("feat: add: thing"),
            MsgPieces {
                custom_prefix: String::new(),
                type_prefix: "feat".to_string(),
                description: "add: thing".to_string(),
            }
        );
    }

    #[test]
    fn keeps_existing_prefix_and_description() {
        assert_eq!(
            generate_msg(&[change('A', "foo.txt", "")], Some("feat: my words")).unwrap(),
            "feat: create foo.txt my words"
        );
        assert_eq!(
            generate_msg(&[change('M', "foo.txt", "")], Some("fix: rebuild cache")).unwrap(),
            "fix: update foo.txt rebuild cache"
        );
        assert_eq!(
            generate_msg(&[change('M', "foo.txt", "")], Some("JIRA-1 chore: tidy")).unwrap(),
            "JIRA-1 chore: update foo.txt tidy"
        );
        assert_eq!(
            generate_msg(&[change('M', "foo.txt", "")], Some("manual description")).unwrap(),
            "chore: update foo.txt manual description"
        );
    }

    #[test]
    fn treats_custom_prefix_without_type_as_the_prefix() {
        assert_eq!(
            generate_msg(&[change('A', "foo.txt", "")], Some("JIRA-1: words")).unwrap(),
            "JIRA-1: create foo.txt words"
        );
    }

    #[test]
    fn ignores_empty_old_message() {
        assert_eq!(
            generate_msg(&[change('A', "foo.txt", "")], Some("")).unwrap(),
            "feat: create foo.txt"
        );
    }

    #[test]
    fn exposes_actions() {
        assert_eq!(action_of(&change('M', "a", "")).unwrap(), Action::Update);
        assert!(action_of(&change('?', "a", "")).is_err());
    }

    #[test]
    fn handles_zero_changes() {
        assert_eq!(generate_msg(&[], None).unwrap(), "");
    }

    #[test]
    fn tests_has_conventional_prefix() {
        let policy = Policy::default();
        assert!(has_conventional_prefix("feat: add thing", &policy));
        assert!(has_conventional_prefix("fix(cli): add thing", &policy));
        assert!(has_conventional_prefix("chore!: breaking", &policy));
        assert!(has_conventional_prefix("build(deps)!: bump", &policy));

        assert!(!has_conventional_prefix("Add chat import", &policy));
        assert!(!has_conventional_prefix(
            "if current path is \"./\" then replace message with:...",
            &policy
        ));
        assert!(!has_conventional_prefix("Note: please check", &policy));
        assert!(!has_conventional_prefix("docs:update", &policy));
    }

    #[test]
    fn formats_subject_start_casing() {
        assert_eq!(format_subject_start("Add chat import"), "add chat import");
        assert_eq!(format_subject_start("Fix null check"), "fix null check");
        assert_eq!(format_subject_start("CLI option"), "CLI option");
        assert_eq!(format_subject_start("already lower"), "already lower");
    }

    #[test]
    fn formats_chat_header_with_policy() {
        let policy = Policy {
            types: Some(vec!["feat".to_string(), "docs".to_string()]),
            strip_full_stop: Some(".".to_string()),
            header_max_length: Some(120),
            ..Policy::default()
        };

        let changes = [change('M', "src/chat.rs", "")];

        // Missing prefix gets auto-added and trailing dots/colons stripped
        assert_eq!(
            format_chat_header(
                "if current path is \"./\" then replace message with:...",
                &changes,
                &policy
            ),
            "feat: if current path is \"./\" then replace message with"
        );

        // Capitalized subject gets lowercased
        assert_eq!(
            format_chat_header("Add chat import", &changes, &policy),
            "feat: add chat import"
        );

        // Existing prefix is preserved
        assert_eq!(
            format_chat_header("docs: update usage guide.", &changes, &policy),
            "docs: update usage guide"
        );

        // Empty policy leaves subject as-is
        assert_eq!(
            format_chat_header("raw subject", &changes, &Policy::default()),
            "raw subject"
        );

        // When all changed files are markdown, it uses docs prefix even with feat keywords
        let doc_changes = [change('M', "README.md", "")];
        assert_eq!(
            format_chat_header(
                "add option at \"mm.json\" file that auto commit with only `mm` CLI - no",
                &doc_changes,
                &policy
            ),
            "docs: add option at \"mm.json\" file that auto commit with only `mm` CLI - no"
        );
        assert_eq!(
            format_chat_header("create unit test from xlsx", &doc_changes, &policy),
            "docs: create unit test from xlsx"
        );
        assert_eq!(
            format_chat_header("implement auto-add option", &doc_changes, &policy),
            "docs: implement auto-add option"
        );
        assert_eq!(
            format_chat_header("refresh guide contents", &doc_changes, &policy),
            "docs: refresh guide contents"
        );

        // When changes include code files, feat keywords produce feat prefix
        let code_changes = [change('M', "src/cli.rs", "")];
        assert_eq!(
            format_chat_header(
                "add option at \"mm.json\" file that auto commit with only `mm` CLI - no",
                &code_changes,
                &policy
            ),
            "feat: add option at \"mm.json\" file that auto commit with only `mm` CLI - no"
        );
        assert_eq!(
            format_chat_header("create unit test from xlsx", &code_changes, &policy),
            "feat: create unit test from xlsx"
        );
        assert_eq!(
            format_chat_header("implement auto-add option", &code_changes, &policy),
            "feat: implement auto-add option"
        );
    }

    #[test]
    fn detects_feat_keywords() {
        assert!(includes_feat_keyword("add option at mm.json"));
        assert!(includes_feat_keyword("Add option at mm.json"));
        assert!(includes_feat_keyword("create unit test"));
        assert!(includes_feat_keyword("creating new components"));
        assert!(includes_feat_keyword("implement auto-add"));
        assert!(includes_feat_keyword("implementation of cache"));
        assert!(includes_feat_keyword("please add support for codex"));
        assert!(!includes_feat_keyword("address issue in parser"));
        assert!(!includes_feat_keyword("fix bug in login"));
        assert!(!includes_feat_keyword("update README.md"));
    }

    #[test]
    fn serializes_a_conventional_message_as_json() {
        let changes = [
            FileChange::new('M', "src/main.rs".to_string(), "".to_string()),
            FileChange::new('A', "docs/guide.md".to_string(), "".to_string()),
        ];

        let json: serde_json::Value = serde_json::from_str(&message_json(
            "feat(core): add retry logic\n\nRetries failed requests.",
            &changes,
        ))
        .unwrap();

        assert_eq!(json["type"], "feat");
        assert_eq!(json["scope"], "core");
        assert_eq!(json["subject"], "add retry logic");
        assert_eq!(json["body"], "Retries failed requests.");
        assert_eq!(
            json["files"],
            serde_json::json!(["src/main.rs", "docs/guide.md"])
        );
    }

    #[test]
    fn serializes_a_plain_message_as_json() {
        let changes = [FileChange::new(
            'M',
            "README.md".to_string(),
            "".to_string(),
        )];

        let json: serde_json::Value =
            serde_json::from_str(&message_json("update README.md", &changes)).unwrap();

        assert_eq!(json["type"], serde_json::Value::Null);
        assert_eq!(json["scope"], serde_json::Value::Null);
        assert_eq!(json["subject"], "update README.md");
        assert_eq!(json["body"], "");
        assert_eq!(json["files"], serde_json::json!(["README.md"]));
    }

    #[test]
    fn json_uses_the_rename_destination_path() {
        let changes = [FileChange::new(
            'R',
            "src/old.rs".to_string(),
            "src/new.rs".to_string(),
        )];

        let json: serde_json::Value =
            serde_json::from_str(&message_json("chore: rename old.rs to new.rs", &changes))
                .unwrap();

        assert_eq!(json["files"], serde_json::json!(["src/new.rs"]));
    }

    #[test]
    fn split_header_rejects_non_conventional_prefixes() {
        assert_eq!(
            split_header("Note: remember this"),
            (None, None, "Note: remember this".to_string())
        );
        assert_eq!(
            split_header("JIRA-1: fix login"),
            (None, None, "JIRA-1: fix login".to_string())
        );
        assert_eq!(
            split_header("feat!: drop support"),
            (Some("feat".to_string()), None, "drop support".to_string())
        );
        assert_eq!(
            split_header("build(deps): bump serde"),
            (
                Some("build".to_string()),
                Some("deps".to_string()),
                "bump serde".to_string()
            )
        );
    }
}
