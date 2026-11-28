#![forbid(unsafe_code)]
//! `ForgeHub` CLI binary (`forgehub`, aliased to `fg`).
//!
//! Local commands (`init`, `record`, `run`, `list`, `show`, `search`,
//! `tag`, `rename`, `delete`, `edit`, `parameterize`, `clone`,
//! `import`, `export`, `analyze`, `stats`, `backup`, `restore`,
//! `doctor`, `alias`, `completions`) work fully offline. Cloud
//! commands arrive in Steps 11–13; the name resolution order in
//! spec-cli §6 already reserves their place.

mod analyze;
mod backup;
mod cache;
mod cloud;
mod cloudrun;
mod cmds;
mod collections_cmd;
mod config_cmd;
mod exit;
mod history;
mod history_cmd;
mod output;
mod parity;
mod prompt;
mod record;
mod runner;
mod selfcheck;
mod store;
mod sync;
mod topics;
mod trust;
mod tui;
mod update;

use clap::{Parser, Subcommand};
use clap_complete::engine::{ArgValueCompleter, CompletionCandidate};
use std::io::BufRead;
use std::process::ExitCode;

/// Subcommand names the shorthand must not swallow. Mirrors the
/// reserved-word list in `forge-core` for the commands that exist or
/// are planned; an unknown first word is treated as a snippet name.
const KNOWN_COMMANDS: &[&str] = &[
    "run",
    "init",
    "record",
    "list",
    "show",
    "search",
    "find",
    "tag",
    "rename",
    "delete",
    "edit",
    "new",
    "lint",
    "login",
    "logout",
    "whoami",
    "push",
    "pull",
    "fork",
    "status",
    "diff",
    "history",
    "rollback",
    "clone",
    "import",
    "export",
    "analyze",
    "parameterize",
    "stats",
    "backup",
    "restore",
    "doctor",
    "alias",
    "completions",
    "ui",
    "cache",
    "config",
    "collection",
    "update",
    "trust",
    "activity",
    "self-check",
    "remote",
    "help",
];

/// Dynamic completion: local snippet names plus cached
/// `owner/name` references for name-taking commands (Peak B2).
/// Called by the shell through the `clap_complete` env protocol
/// (`COMPLETE=<shell> forgehub`); never runs during normal use.
fn complete_snippet_name(current: &std::ffi::OsStr) -> Vec<CompletionCandidate> {
    let Ok(store) = store::Store::open() else {
        return Vec::new();
    };
    let prefix = current.to_string_lossy();
    let cached = cache::entries(&store)
        .iter()
        .map(|e| format!("{}/{}", e.owner, e.name))
        .collect();
    merge_candidates(store.names(), cached, &prefix)
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

/// Merge local names and cached `owner/name` references into one
/// sorted, de-duplicated candidate list matching `prefix`.
fn merge_candidates(locals: Vec<String>, cached: Vec<String>, prefix: &str) -> Vec<String> {
    let mut all: Vec<String> = locals
        .into_iter()
        .chain(cached)
        .filter(|n| n.starts_with(prefix))
        .collect();
    all.sort();
    all.dedup();
    all
}

/// Long `--version` output (Step 21): version, source commit
/// and build date, e.g. `forgehub 0.1.0 (91deb5f0abcd, built 2026-11-19)`.
const LONG_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("FORGEHUB_BUILD_SHA"),
    ", built ",
    env!("FORGEHUB_BUILD_DATE"),
    ")"
);

#[derive(Parser)]
#[command(
    name = "forgehub",
    version,
    long_version = LONG_VERSION,
    about = "ForgeHub - a cloud home for shell command snippets",
    long_about = "Save shell command snippets once, run them anywhere with `fg <name>`. \
                  Local commands work fully offline; cloud commands (login, push, pull, fork) sync with your ForgeHub server.",
    after_help = "Concepts: fg help <topic> - alias, trust, hash-pinning, yes, offline"
)]
struct Cli {
    /// Print machine-readable JSON instead of human output.
    #[arg(long, global = true)]
    json: bool,

    /// Skip confirmation prompts (never bypasses hash-change or
    /// third-party trust prompts; see spec-cli §7).
    #[arg(long, short = 'y', global = true)]
    yes: bool,

    /// Verbose request logging to stderr (method, status,
    /// timing; tokens are never printed).
    #[arg(long, short = 'v', global = true, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Offline mode: cloud commands fail fast with an offline
    /// message; local commands and `run --offline` still work.
    #[arg(long, global = true)]
    offline: bool,

    /// Colour output: `auto` colours only on a capable terminal
    /// and honours `NO_COLOR`; `never` is always plain. Default:
    /// the `color` key from `fg config`, else `auto`.
    #[arg(long, global = true, value_enum)]
    color: Option<output::ColorMode>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(next_help_heading = "Library")]
    /// Create the `ForgeHub` home and config.
    #[command(after_help = "Examples:\n  fg init")]
    Init,
    /// Create a snippet by pasting commands step-by-step (no execution),
    /// or pass `--live` to capture a live shell session.
    #[command(
        after_help = "Examples:\n  fg record ubuntu-setup --description 'Base packages' --tags ubuntu,setup\n  fg record live-session --live"
    )]
    Record {
        /// Name for the snippet (prompted when omitted).
        name: Option<String>,
        /// Short description.
        #[arg(long)]
        description: Option<String>,
        /// Comma-separated tags.
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        /// Overwrite an existing snippet with the same name.
        #[arg(long)]
        force: bool,
        /// Capture a live interactive shell session instead of pasting steps.
        #[arg(long)]
        live: bool,
        /// After saving, offer to push to the cloud (when logged in).
        #[arg(long)]
        push: bool,
    },
    /// Run a snippet by name.
    #[command(after_help = "Examples:\n  fg run ubuntu-setup
  fg ubuntu-setup            (shorthand)
  fg alice/deploy --dry-run")]
    Run {
        /// Snippet name, or `owner/name` / `name@version` for a
        /// cloud snippet (Step 13).
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// Print the plan and execute nothing (alias: --dry).
        #[arg(long = "dry-run", alias = "dry")]
        dry_run: bool,
        /// Confirm each step before running it (steps mode).
        #[arg(long)]
        step: bool,
        /// Do not write fetched snippets to the run cache.
        #[arg(long)]
        no_cache: bool,
        /// Run from the local cache only; never fetch.
        #[arg(long)]
        offline: bool,
        /// KEY=value variable assignments.
        #[arg(value_name = "KEY=value")]
        assignments: Vec<String>,
    },
    /// List local snippets.
    #[command(after_help = "Examples:\n  fg list --long
  fg list --tag ubuntu
  fg list --sort recent --since 7d")]
    List {
        /// Only show snippets with this tag.
        #[arg(long)]
        tag: Option<String>,
        /// Only show snippets whose last-synced visibility
        /// matches (public, unlisted or private).
        #[arg(long)]
        visibility: Option<String>,
        /// Sort order (default: as listed).
        #[arg(long, value_enum)]
        sort: Option<cmds::SortKey>,
        /// Only show snippets modified within this duration
        /// (e.g. 30m, 24h, 7d, 2w).
        #[arg(long)]
        since: Option<String>,
        /// Show a table with mode, shell and hash for each snippet.
        #[arg(long)]
        long: bool,
    },
    /// Show a snippet (card + numbered commands).
    #[command(after_help = "Examples:\n  fg show ubuntu-setup")]
    Show {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
    },
    /// Search local snippets (name, description, tags, commands).
    #[command(after_help = "Examples:\n  fg search docker
  fg search docker --tag ubuntu --long")]
    Search {
        /// Search text.
        query: String,
        /// Only show snippets with this tag.
        #[arg(long)]
        tag: Option<String>,
        /// Only show snippets whose last-synced visibility
        /// matches (public, unlisted or private).
        #[arg(long)]
        visibility: Option<String>,
        /// Sort order (default: as listed).
        #[arg(long, value_enum)]
        sort: Option<cmds::SortKey>,
        /// Only show snippets modified within this duration
        /// (e.g. 30m, 24h, 7d, 2w).
        #[arg(long)]
        since: Option<String>,
        /// Show the long table instead of compact rows.
        #[arg(long)]
        long: bool,
    },
    /// Fuzzy-find snippets by name (local library + cached cloud
    /// names), ranked.
    #[command(after_help = "Examples:\n  fg find dep
  fg find dep --plain")]
    Find {
        /// Fuzzy query (characters in order, not necessarily
        /// adjacent).
        query: String,
        /// Print bare names only, one per line (for piping into
        /// tools like fzf).
        #[arg(long)]
        plain: bool,
        /// Maximum number of matches to print.
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
    /// Add or remove tags: fg tag <name> add|remove <tag>…
    #[command(after_help = "Examples:\n  fg tag ubuntu-setup add ubuntu base")]
    Tag {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// `add` or `remove`.
        action: String,
        /// Tags to add or remove.
        tags: Vec<String>,
    },
    /// Rename a local snippet.
    #[command(after_help = "Examples:\n  fg rename old-name new-name")]
    Rename {
        /// Current name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        old: String,
        /// New name.
        new: String,
    },
    /// Delete a local snippet.
    #[command(after_help = "Examples:\n  fg delete ubuntu-setup")]
    Delete {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
    },
    /// Create a snippet from a template and open it in $EDITOR;
    /// validation errors loop back into the editor.
    #[command(after_help = "Examples:\n  fg new deploy
  fg new deploy --script")]
    New {
        /// Name for the new snippet.
        name: String,
        /// Start from the script-mode template (default: steps).
        #[arg(long)]
        script: bool,
    },
    /// Lint a snippet (danger lints + secret scan) without
    /// running anything. Exit 0 clean, 1 warnings, 2 blocking.
    #[command(after_help = "Examples:\n  fg lint ubuntu-setup")]
    Lint {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
    },
    /// Edit a snippet in $EDITOR; invalid edits are rolled back.
    /// An `owner/name` reference edits your cloud snippet and
    /// pushes the result as a new version after confirmation.
    #[command(after_help = "Examples:\n  fg edit ubuntu-setup
  fg edit alice/deploy")]
    Edit {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
    },
    /// Turn repeated literals into variables.
    #[command(after_help = "Examples:\n  fg parameterize deploy --literal eu-west-1 --as region")]
    Parameterize {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// A literal to parameterize (repeat with --as; pairs apply directly).
        #[arg(long = "literal", value_name = "TEXT")]
        literals: Vec<String>,
        /// Variable name for the preceding --literal.
        #[arg(long = "as", value_name = "NAME")]
        as_names: Vec<String>,
    },
    /// Duplicate a local snippet under a new name.
    #[command(after_help = "Examples:\n  fg clone ubuntu-setup laptop-setup")]
    Clone {
        /// Existing name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// New name.
        new: String,
    },
    /// Import snippet file(s) (`ForgeHub` or Forgenesis format).
    #[command(after_help = "Examples:\n  fg import snippets.yaml
  fg import --from-forgenesis")]
    Import {
        /// A snippet file, or a directory of snippet files.
        /// Optional with --from-forgenesis.
        file: Option<std::path::PathBuf>,
        /// Import from the Forgenesis workflows directory instead
        /// ($`FORGENESIS_HOME/workflows` or ~/.forgenesis/workflows).
        #[arg(long)]
        from_forgenesis: bool,
        /// Import a public GitHub Gist by URL: the server
        /// fetches it (ADR 0010) and imports its files as
        /// private snippets.
        #[arg(long)]
        from_gist: Option<String>,
        /// Registry base URL for --from-gist (default:
        /// `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
        /// Save under a different name (single file only).
        #[arg(long)]
        name: Option<String>,
        /// Overwrite existing snippets with the same name.
        #[arg(long)]
        force: bool,
    },
    /// Export a snippet as YAML (to stdout or a file).
    #[command(after_help = "Examples:\n  fg export ubuntu-setup --out ubuntu-setup.yaml")]
    Export {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// Write to this file instead of stdout.
        #[arg(long, short = 'o')]
        out: Option<std::path::PathBuf>,
    },
    /// Mine shell history for repeated command sequences.
    #[command(after_help = "Examples:\n  fg analyze --dry")]
    Analyze {
        /// Minimum repetitions before a sequence is reported.
        #[arg(long)]
        min_count: Option<u32>,
        /// Maximum number of candidates to show.
        #[arg(long, default_value_t = 10)]
        limit: usize,
        /// Longest command sequence to look for.
        #[arg(long)]
        max_len: Option<usize>,
        /// Print candidates only; create nothing.
        #[arg(long = "dry", alias = "dry-run")]
        dry: bool,
        /// Read this history file instead of auto-detecting one.
        #[arg(long)]
        file: Option<std::path::PathBuf>,
    },
    /// Show run statistics from history.db.
    #[command(after_help = "Examples:\n  fg stats")]
    Stats {
        /// Maximum number of snippets in the ranking.
        #[arg(long, default_value_t = 10)]
        limit: u32,
        /// Explain the saved-time formula.
        #[arg(long)]
        explain: bool,
    },
    /// Write a backup archive (default: backups/forgehub-backup-<timestamp>.tar).
    #[command(after_help = "Examples:\n  fg backup
  fg backup --out ~/forgehub-backup.tar")]
    Backup {
        /// Back up only this snippet (plus the config).
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: Option<String>,
        /// Output file instead of the default location.
        #[arg(long, short = 'o')]
        out: Option<String>,
    },
    /// Restore snippets from a backup archive.
    #[command(after_help = "Examples:\n  fg restore ~/forgehub-backup.tar")]
    Restore {
        /// Backup file (default: the newest in the backups directory).
        file: Option<std::path::PathBuf>,
        /// Also restore config.yaml from the archive.
        #[arg(long)]
        config: bool,
        /// Overwrite without asking (same as -y).
        #[arg(long)]
        force: bool,
    },
    #[command(next_help_heading = "Cloud")]
    /// Log in to a `ForgeHub` server (device-code flow in the browser).
    #[command(after_help = "Examples:\n  fg login
  fg login --registry https://forgehub.example.com")]
    Login {
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
        /// Read an API token from stdin instead of the device flow (for CI).
        #[arg(long)]
        token: bool,
    },
    /// Log out: delete the stored credential for a registry.
    #[command(after_help = "Examples:\n  fg logout --revoke")]
    Logout {
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
        /// Also revoke the token server-side.
        #[arg(long)]
        revoke: bool,
    },
    /// Show the current login (username, registry, token, scopes).
    #[command(after_help = "Examples:\n  fg whoami")]
    Whoami {
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Push a local snippet to the cloud (create or new version).
    #[command(after_help = "Examples:\n  fg push ubuntu-setup --public
  fg push --all")]
    Push {
        /// Local snippet name (omit with --all).
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: Option<String>,
        /// Push every local snippet and print a summary.
        #[arg(long)]
        all: bool,
        /// Show what would be pushed; change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Make the snippet public.
        #[arg(long, conflicts_with_all = ["unlisted", "private"])]
        public: bool,
        /// Make the snippet unlisted.
        #[arg(long, conflicts_with = "private")]
        unlisted: bool,
        /// Make the snippet private (the default for new snippets).
        #[arg(long)]
        private: bool,
        /// Version message for the push.
        #[arg(short = 'm', long)]
        message: Option<String>,
        /// Push under a different remote name.
        #[arg(long = "as")]
        as_name: Option<String>,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Pull a cloud snippet into the local library.
    #[command(after_help = "Examples:\n  fg pull alice/deploy
  fg pull ubuntu-setup --force")]
    Pull {
        /// `owner/name`, or a bare name for your own snippet.
        /// Required unless --all is given.
        #[arg(required_unless_present = "all", add = ArgValueCompleter::new(complete_snippet_name))]
        reference: Option<String>,
        /// Pull every tracked snippet plus remote-only ones.
        #[arg(long)]
        all: bool,
        /// Show what would be pulled; change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Save under a different local name.
        #[arg(long = "as", conflicts_with = "all")]
        as_name: Option<String>,
        /// Pull a specific version instead of the latest.
        #[arg(long, conflicts_with = "all")]
        version: Option<i64>,
        /// Overwrite an existing local snippet without asking.
        #[arg(long)]
        force: bool,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Compare local snippets with the cloud (ahead/behind/diverged).
    #[command(after_help = "Examples:\n  fg status
  fg status ubuntu-setup")]
    Status {
        /// Only this snippet (default: everything tracked).
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: Option<String>,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Unified diff of a local snippet against the cloud latest.
    #[command(after_help = "Examples:\n  fg diff ubuntu-setup")]
    Diff {
        /// Local snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Show a cloud snippet's version history (versions are
    /// immutable; local-only snippets have none).
    #[command(after_help = "Examples:\n  fg history ubuntu-setup\n  fg history anna/ubuntu-setup")]
    History {
        /// Snippet reference: name or owner/name.
        reference: String,
        /// How many versions to list at most.
        #[arg(long, default_value_t = 50)]
        limit: u32,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Show the account activity log (Peak C7): sign-ins,
    /// snippet creates/pushes/forks, token changes and trust
    /// grants, newest first. The same log is in the web app
    /// under Settings - Security, exportable as JSON.
    #[command(after_help = "Examples:\n  fg activity\n  fg activity --limit 10 --json")]
    Activity {
        /// How many events to list at most (1-200).
        #[arg(long, default_value_t = 50)]
        limit: i64,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Verify this binary against the published release
    /// checksums (Peak C10). Always prints the binary's own
    /// SHA-256; with --archive it verifies a downloaded
    /// release archive against the published SHA256SUMS
    /// (fetched online, or read from --sums offline).
    #[command(
        after_help = "Examples:\n  fg self-check\n  fg self-check --archive forgehub-v0.1.6-x86_64-unknown-linux-musl.tar.gz\n  fg self-check --archive release.tar.gz --sums SHA256SUMS"
    )]
    SelfCheck {
        /// A downloaded release archive to verify.
        #[arg(long)]
        archive: Option<std::path::PathBuf>,
        /// A local SHA256SUMS file to verify against
        /// (instead of fetching the published one).
        #[arg(long)]
        sums: Option<std::path::PathBuf>,
    },
    /// Roll a snippet back: publish an old version's content
    /// as a NEW version (history is never rewritten).
    #[command(after_help = "Examples:\n  fg rollback ubuntu-setup 2")]
    Rollback {
        /// Snippet reference: name or owner/name (your own).
        reference: String,
        /// The version whose content to restore.
        version: i64,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Fork someone's snippet into your account (server-side).
    #[command(after_help = "Examples:\n  fg fork alice/deploy --as my-deploy")]
    Fork {
        /// `owner/name` of the snippet to fork.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        reference: String,
        /// Name for the fork (default: the source name).
        #[arg(long = "as")]
        as_name: Option<String>,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Inspect and manage your cloud snippets.
    #[command(after_help = "Examples:\n  fg remote list
  fg remote search docker
  fg remote list --stars")]
    Remote {
        #[command(subcommand)]
        action: RemoteCommand,
    },
    #[command(next_help_heading = "Safety")]
    /// Manage execution trust for cloud snippets (Step 13):
    /// `trust list`, `trust revoke <owner/name>`, or approve an
    /// exact snippet directly: `trust <owner/name@hash>`.
    #[command(args_conflicts_with_subcommands = true)]
    #[command(after_help = "Examples:\n  fg trust list
  fg trust alice/deploy@3")]
    Trust {
        #[command(subcommand)]
        action: Option<TrustCommand>,
        /// Shorthand for `trust add`: `owner/name@hash` or
        /// `owner/name@version`.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        reference: Option<String>,
    },
    #[command(next_help_heading = "Tools")]
    /// Check the environment and library health.
    #[command(after_help = "Examples:\n  fg doctor
  fg doctor alias")]
    Doctor {
        /// Only run checks for this topic (e.g. alias, rust, python).
        topic: Option<String>,
    },
    /// Manage the `fg` shell alias (install|uninstall|show).
    #[command(after_help = "Examples:\n  fg alias install
  fg alias show")]
    Alias {
        /// install, uninstall or show.
        action: String,
        /// Shell to manage (bash, zsh or fish; default: $SHELL or bash).
        #[arg(long)]
        shell: Option<String>,
    },
    /// Print shell completions (dynamic: local snippet names included).
    #[command(after_help = "Examples:\n  fg completions bash")]
    Completions {
        /// Shell: bash, zsh, fish, powershell or elvish.
        shell: clap_complete::Shell,
    },
    /// Browse snippets in a terminal UI (Local · Mine · Explore).
    #[command(after_help = "Examples:\n  fg ui")]
    Ui,
    #[command(next_help_heading = "Safety")]
    /// Inspect and manage the cloud run cache.
    #[command(after_help = "Examples:\n  fg cache list
  fg cache clear")]
    Cache {
        #[command(subcommand)]
        action: CacheCommand,
    },
    /// Manage snippet collections: ordered runbooks you can
    /// share and run end to end with `fg run <collection>`.
    #[command(
        after_help = "Examples:\n  fg collection create deploy\n  fg collection add deploy anna/restart-api\n  fg collection show deploy\n  fg run deploy"
    )]
    Collection {
        /// Registry to talk to (default: the active login).
        #[arg(long)]
        registry: Option<String>,
        #[command(subcommand)]
        action: CollectionCommand,
    },
    #[command(next_help_heading = "Tools")]
    /// Read and write the local configuration (registry, colour,
    /// shell, default visibility, cache size). No secrets: tokens
    /// stay in the credential store.
    #[command(
        after_help = "Examples:\n  fg config list\n  fg config get color\n  fg config set color never\n  fg config set registry_url https://forgehub.example"
    )]
    Config {
        #[command(subcommand)]
        action: ConfigCommand,
    },
    #[command(next_help_heading = "Cloud")]
    /// Check whether a newer `ForgeHub` is available (never
    /// downloads or replaces anything).
    #[command(after_help = "Examples:\n  fg update --check")]
    Update {
        /// Only check; there is no self-update mode.
        #[arg(long)]
        check: bool,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
}

/// Subcommands of `cache` (Step 18).
#[derive(Subcommand)]
enum CacheCommand {
    /// List cached cloud snippets with sizes.
    List,
    /// Remove every cached snippet.
    Clear,
    /// Print the cache directory path.
    Path,
    /// Evict least-recently-used entries until the cache fits
    /// the given size (e.g. 50MB, 500KB, 2GB).
    Prune {
        /// Maximum cache size after pruning.
        #[arg(long)]
        max_size: String,
    },
}

/// Subcommands of `collection` (Peak C1).
#[derive(Subcommand)]
enum CollectionCommand {
    /// List your collections.
    List,
    /// Create a collection.
    Create {
        /// Collection name (same rules as snippet names).
        name: String,
        /// Short description.
        #[arg(long)]
        description: Option<String>,
        /// Collection visibility: private|unlisted|public.
        #[arg(long, default_value = "private")]
        visibility: String,
    },
    /// Show a collection and its items in order (a bare name
    /// means one of yours; use owner/name for someone else's).
    Show {
        /// Collection reference: name or owner/name.
        refr: String,
    },
    /// Add a snippet (owner/name) to a collection.
    Add {
        /// Collection name (yours).
        collection: String,
        /// Snippet reference: owner/name.
        snippet: String,
    },
    /// Remove a snippet (owner/name) from a collection.
    Remove {
        /// Collection name (yours).
        collection: String,
        /// Snippet reference: owner/name.
        snippet: String,
    },
    /// Set the item order: list every item as owner/name, in
    /// the new order.
    Order {
        /// Collection name (yours).
        collection: String,
        /// Every item, in the new order.
        items: Vec<String>,
    },
    /// Change a collection's visibility.
    Visibility {
        /// Collection name (yours).
        collection: String,
        /// private|unlisted|public.
        visibility: String,
    },
    /// Delete a collection (the snippets are not deleted).
    Delete {
        /// Collection name (yours).
        collection: String,
    },
    /// Mint a read-only share link for a collection (Peak C6,
    /// ADR 0011). The full URL is printed once - only its hash
    /// is stored. Anyone with the link can read the
    /// collection's current snippets; the link expires and can
    /// be revoked with `collection unshare`.
    Share {
        /// Collection name (yours).
        collection: String,
        /// Expiry: 1, 7 or 30 days.
        #[arg(long, default_value_t = 7)]
        days: i64,
    },
    /// List a collection's share links (prefixes only).
    Shares {
        /// Collection name (yours).
        collection: String,
    },
    /// Revoke a share link by its id (see `collection shares`).
    Unshare {
        /// Collection name (yours).
        collection: String,
        /// Link id.
        id: i64,
    },
}

/// Subcommands of `config` (Peak B9).
#[derive(Subcommand)]
enum ConfigCommand {
    /// List every config key with its effective value and source.
    List,
    /// Print one key's effective value.
    Get {
        /// Key name (see `fg config list`).
        key: String,
    },
    /// Validate and save one key's value.
    Set {
        /// Key name (see `fg config list`).
        key: String,
        /// The new value.
        value: String,
    },
}

/// Subcommands of `trust` (Step 13).
#[derive(Subcommand)]
enum TrustCommand {
    /// List trusted cloud snippets.
    List,
    /// Revoke trust for one snippet.
    Revoke {
        /// `owner/name` whose trust should be removed.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        reference: String,
    },
    /// Approve an exact snippet without running it.
    Add {
        /// `owner/name@hash` or `owner/name@version`.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        reference: String,
    },
    /// Show one trust pin in full, with the diff against the
    /// newest cached copy when it changed.
    Show {
        /// `owner/name` whose trust pin to show.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        reference: String,
    },
}

/// Dispatch for `trust` (Step 13).
fn dispatch_trust(
    store: &store::Store,
    stdin: &mut impl BufRead,
    action: Option<TrustCommand>,
    reference: Option<String>,
    json: bool,
) -> anyhow::Result<i32> {
    match (action, reference) {
        (Some(TrustCommand::List), _) | (None, None) => cloudrun::cmd_trust_list(store, json),
        (Some(TrustCommand::Revoke { reference }), _) => {
            cloudrun::cmd_trust_revoke(store, &reference, json)
        }
        (Some(TrustCommand::Add { reference }), _) => {
            cloudrun::cmd_trust_add(store, stdin, &reference, json)
        }
        (Some(TrustCommand::Show { reference }), _) => {
            cloudrun::cmd_trust_show(store, &reference, json)
        }
        (None, Some(reference)) => cloudrun::cmd_trust_add(store, stdin, &reference, json),
    }
}

/// Subcommands of `remote` (Step 12).
#[derive(Subcommand)]
enum RemoteCommand {
    /// List your cloud snippets (or your stars with --stars).
    List {
        /// List snippets you have starred instead.
        #[arg(long)]
        stars: bool,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Show one cloud snippet in full.
    Show {
        /// `owner/name`, or a bare name for your own snippet.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        reference: String,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Delete one of your cloud snippets (soft-delete, 30-day undo).
    Delete {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Change a snippet's visibility: public|unlisted|private.
    Visibility {
        /// Snippet name.
        #[arg(add = ArgValueCompleter::new(complete_snippet_name))]
        name: String,
        /// The new visibility.
        visibility: String,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
    /// Search public snippets on the registry.
    Search {
        /// Search text.
        query: String,
        /// Registry base URL (default: `FORGEHUB_REGISTRY` or config).
        #[arg(long)]
        registry: Option<String>,
    },
}

/// Dispatch for `import` (path resolution lives here so `run_cli`
/// stays a flat match).
fn dispatch_import(
    store: &store::Store,
    file: Option<std::path::PathBuf>,
    from_forgenesis: bool,
    name: Option<&str>,
    force: bool,
    json: bool,
) -> anyhow::Result<i32> {
    let target = if from_forgenesis {
        parity::forgenesis_workflows_dir()
    } else {
        file.ok_or_else(|| {
            exit::CliError::failure(
                "forgehub: import needs a file or directory\n  what: no path was given\n  fix: fg import <path>, or fg import --from-forgenesis",
            )
        })?
    };
    parity::cmd_import(store, &target, name, force, json)
}

/// Dispatch for `restore` (default archive + confirmation gate).
fn dispatch_restore(
    store: &store::Store,
    stdin: &mut impl BufRead,
    file: Option<std::path::PathBuf>,
    config: bool,
    force: bool,
    cli: &Cli,
) -> anyhow::Result<i32> {
    let archive = match file {
        Some(f) => f,
        None => backup::newest_backup(store).ok_or_else(|| {
            exit::CliError::failure(
                "forgehub: no backups found\n  what: the backups directory has no archives\n  fix: run `fg backup` first, or pass an archive path",
            )
        })?,
    };
    if !cli.yes && !force {
        if !prompt::stdin_is_tty() {
            return Err(exit::CliError::refused(
                "forgehub: not confirmed\n  what: restore overwrites local snippets and needs confirmation\n  fix: pass --yes (-y) or --force to restore without prompting",
            )
            .into());
        }
        if !prompt::ask_yes_no(
            stdin,
            "Restore will overwrite local snippets with the archive's versions. Continue?",
        ) {
            if cli.json {
                println!(
                    "{}",
                    serde_json::json!({ "restored": 0, "cancelled": true })
                );
            } else {
                println!("Restore cancelled.");
            }
            return Ok(2);
        }
    }
    let count = backup::cmd_restore(store, &archive, config, cli.json)?;
    if cli.json {
        println!(
            "{}",
            serde_json::json!({ "restored": count, "archive": archive.display().to_string() })
        );
    }
    Ok(0)
}

/// The `completions` registration snippet for a shell (dynamic
/// completion through the COMPLETE env protocol).
fn completions_snippet(shell: clap_complete::Shell) -> anyhow::Result<&'static str> {
    Ok(match shell {
        clap_complete::Shell::Bash => "source <(COMPLETE=bash forgehub)",
        clap_complete::Shell::Zsh => "source <(COMPLETE=zsh forgehub)",
        clap_complete::Shell::Fish => "COMPLETE=fish forgehub | source",
        clap_complete::Shell::PowerShell => {
            "$env:COMPLETE = \"powershell\"; forgehub | Out-String | Invoke-Expression; Remove-Item Env:\\COMPLETE"
        }
        clap_complete::Shell::Elvish => "eval (E:COMPLETE=elvish forgehub | slurp)",
        _ => {
            return Err(exit::CliError::failure(
                "forgehub: unsupported shell for completions",
            )
            .into())
        }
    })
}

/// Dispatch for `parameterize` (validates the --literal/--as pairs).
fn dispatch_parameterize(
    store: &store::Store,
    stdin: &mut impl BufRead,
    name: &str,
    literals: Vec<String>,
    as_names: Vec<String>,
    yes: bool,
    json: bool,
) -> anyhow::Result<i32> {
    if literals.len() != as_names.len() {
        return Err(exit::CliError::failure(format!(
            "forgehub: --literal and --as must come in pairs\n  what: got {} --literal and {} --as\n  fix: fg parameterize {name} --literal TEXT --as NAME",
            literals.len(),
            as_names.len()
        ))
        .into());
    }
    let pairs: Vec<(String, String)> = literals.into_iter().zip(as_names).collect();
    parity::cmd_parameterize(store, stdin, name, yes, json, &pairs)
}

/// The cloud commands (Steps 11–12), dispatched separately so
/// `run_cli` stays a flat local-command match. Returns `None`
/// for local commands.
/// Dispatch `fg collection ...` (Peak C1).
fn dispatch_collection(
    store: &store::Store,
    stdin: &mut impl BufRead,
    json: bool,
    yes: bool,
    registry: Option<&str>,
    action: &CollectionCommand,
) -> anyhow::Result<i32> {
    let args = collections_cmd::Args {
        store,
        json,
        yes,
        registry,
    };
    match action {
        CollectionCommand::List => collections_cmd::cmd_list(&args, stdin),
        CollectionCommand::Create {
            name,
            description,
            visibility,
        } => collections_cmd::cmd_create(&args, stdin, name, description.as_deref(), visibility),
        CollectionCommand::Show { refr } => collections_cmd::cmd_show(&args, stdin, refr),
        CollectionCommand::Add {
            collection,
            snippet,
        } => collections_cmd::cmd_add(&args, stdin, collection, snippet),
        CollectionCommand::Remove {
            collection,
            snippet,
        } => collections_cmd::cmd_remove(&args, stdin, collection, snippet),
        CollectionCommand::Order { collection, items } => {
            collections_cmd::cmd_order(&args, stdin, collection, items)
        }
        CollectionCommand::Visibility {
            collection,
            visibility,
        } => collections_cmd::cmd_visibility(&args, stdin, collection, visibility),
        CollectionCommand::Share { collection, days } => {
            collections_cmd::cmd_share(&args, stdin, collection, *days)
        }
        CollectionCommand::Shares { collection } => {
            collections_cmd::cmd_shares(&args, stdin, collection)
        }
        CollectionCommand::Unshare { collection, id } => {
            collections_cmd::cmd_unshare(&args, stdin, collection, *id)
        }
        CollectionCommand::Delete { collection } => {
            collections_cmd::cmd_delete(&args, stdin, collection)
        }
    }
}

fn dispatch_cloud(
    cli: &Cli,
    store: &store::Store,
    stdin: &mut impl BufRead,
) -> Option<anyhow::Result<i32>> {
    let json = cli.json;
    let yes = cli.yes;
    Some(match &cli.command {
        Command::Login { registry, token } => {
            cloud::cmd_login(store, stdin, registry.as_deref(), *token, json)
        }
        Command::Logout { registry, revoke } => {
            cloud::cmd_logout(store, stdin, registry.as_deref(), *revoke, json)
        }
        Command::Whoami { registry } => cloud::cmd_whoami(store, stdin, registry.as_deref(), json),
        Command::Collection { registry, action } => {
            dispatch_collection(store, stdin, json, yes, registry.as_deref(), action)
        }
        Command::Push {
            name,
            all,
            dry_run,
            public,
            unlisted,
            private,
            message,
            as_name,
            registry,
        } => {
            let visibility = if *public {
                Some("public")
            } else if *unlisted {
                Some("unlisted")
            } else if *private {
                Some("private")
            } else {
                None
            };
            // Peak B9: with no visibility flag, a push that
            // CREATES a snippet uses the `default_visibility`
            // config key (existing snippets keep theirs).
            let default_visibility = if visibility.is_none() {
                store.load_config().ok().and_then(|c| c.default_visibility)
            } else {
                None
            };
            sync::cmd_push(
                store,
                stdin,
                name.as_deref(),
                *all,
                visibility,
                message.as_deref(),
                as_name.as_deref(),
                registry.as_deref(),
                json,
                *dry_run,
                default_visibility.as_deref(),
            )
        }
        Command::Pull { .. } => dispatch_pull(cli, store, stdin),
        Command::Status { name, registry } => {
            sync::cmd_status(store, stdin, name.as_deref(), registry.as_deref(), json)
        }
        Command::Diff { name, registry } => {
            sync::cmd_diff(store, stdin, name, registry.as_deref(), json)
        }
        Command::History {
            reference,
            limit,
            registry,
        } => history_cmd::cmd_history(store, stdin, reference, registry.as_deref(), json, *limit),
        Command::Activity { limit, registry } => {
            sync::cmd_activity(store, stdin, registry.as_deref(), *limit, json)
        }
        Command::Rollback {
            reference,
            version,
            registry,
        } => history_cmd::cmd_rollback(
            store,
            stdin,
            reference,
            *version,
            registry.as_deref(),
            yes,
            json,
        ),
        Command::Fork {
            reference,
            as_name,
            registry,
        } => sync::cmd_fork(
            store,
            stdin,
            reference,
            as_name.as_deref(),
            registry.as_deref(),
            json,
        ),
        Command::Remote { action } => dispatch_remote(action, store, stdin, yes, json),
        _ => return None,
    })
}

/// Dispatch for `pull` (split out of `dispatch_cloud` in
/// Peak B7 so every function stays inside the line budget).
fn dispatch_pull(cli: &Cli, store: &store::Store, stdin: &mut impl BufRead) -> anyhow::Result<i32> {
    let Command::Pull {
        reference,
        all,
        dry_run,
        as_name,
        version,
        force,
        registry,
    } = &cli.command
    else {
        unreachable!("dispatch_pull called for a non-pull command")
    };
    if *all {
        return sync::cmd_pull_all(
            store,
            stdin,
            &sync::PullAllArgs {
                dry_run: *dry_run,
                force: *force,
                yes: cli.yes,
                registry: registry.clone(),
                json: cli.json,
            },
        );
    }
    let Some(reference) = reference else {
        unreachable!("clap: reference is required unless --all")
    };
    if *dry_run {
        // A single pull already shows the snippet and asks
        // before overwriting; --dry-run means: show the plan,
        // save nothing.
        return sync::cmd_pull_dry_run(store, stdin, reference, registry.as_deref(), cli.json);
    }
    sync::cmd_pull(
        store,
        stdin,
        reference,
        as_name.as_deref(),
        *version,
        *force,
        cli.yes,
        registry.as_deref(),
        cli.json,
    )
}

/// `forgehub ui` (Step 18): browse in the TUI, then execute
/// the chosen action through the normal command functions -
/// the run/trust confirmation path is the CLI's own.
fn dispatch_ui(
    store: &store::Store,
    stdin: &mut impl BufRead,
    yes: bool,
    json: bool,
) -> anyhow::Result<i32> {
    let Some(action) = tui::run_ui(store)? else {
        return Ok(0);
    };
    let dry = matches!(action, tui::Action::DryRun(_));
    match action {
        tui::Action::Run(item) | tui::Action::DryRun(item) => cmds::cmd_run(
            store,
            stdin,
            &cmds::RunArgs {
                name: item.reference(),
                assignments: Vec::new(),
                yes,
                dry_run: dry,
                json,
                step: false,
                no_cache: false,
                offline: false,
            },
        ),
        tui::Action::Push(item) => {
            if item.owner.is_some() {
                return Err(exit::CliError::failure(format!(
                    "forgehub: `{}` is a cloud snippet\n  what: push uploads a local snippet\n  fix: pull it first (l), edit locally, then push",
                    item.reference()
                ))
                .into());
            }
            let default_visibility = store.load_config().ok().and_then(|c| c.default_visibility);
            sync::cmd_push(
                store,
                stdin,
                Some(&item.name),
                false,
                None,
                None,
                None,
                None,
                json,
                false,
                default_visibility.as_deref(),
            )
        }
        tui::Action::Pull(item) => sync::cmd_pull(
            store,
            stdin,
            &item.reference(),
            None,
            None,
            false,
            yes,
            None,
            json,
        ),
        tui::Action::Fork(item) => {
            sync::cmd_fork(store, stdin, &item.reference(), None, None, json)
        }
        tui::Action::Star(item) => sync::cmd_star(store, stdin, &item.reference(), None, json),
        tui::Action::Edit(item) => {
            if item.owner.is_some() {
                sync::cmd_edit_cloud(store, stdin, &item.reference(), yes, json)
            } else {
                cmds::cmd_edit(store, &item.name, json)
            }
        }
    }
}

/// The `remote …` subcommands (Step 12).
fn dispatch_remote(
    action: &RemoteCommand,
    store: &store::Store,
    stdin: &mut impl BufRead,
    yes: bool,
    json: bool,
) -> anyhow::Result<i32> {
    match action {
        RemoteCommand::List { stars, registry } => {
            sync::cmd_remote_list(store, stdin, *stars, registry.as_deref(), json)
        }
        RemoteCommand::Show {
            reference,
            registry,
        } => sync::cmd_remote_show(store, stdin, reference, registry.as_deref(), json),
        RemoteCommand::Delete { name, registry } => {
            sync::cmd_remote_delete(store, stdin, name, yes, registry.as_deref(), json)
        }
        RemoteCommand::Visibility {
            name,
            visibility,
            registry,
        } => sync::cmd_remote_visibility(
            store,
            stdin,
            name,
            visibility,
            yes,
            registry.as_deref(),
            json,
        ),
        RemoteCommand::Search { query, registry } => {
            sync::cmd_remote_search(store, stdin, query, registry.as_deref(), json)
        }
    }
}

/// Arguments for `record`, bundled to keep the dispatch flat.
#[allow(clippy::struct_excessive_bools)]
struct RecordArgs {
    name: Option<String>,
    description: Option<String>,
    tags: Vec<String>,
    force: bool,
    live: bool,
    push: bool,
    yes: bool,
    json: bool,
}

/// `record`, including the Step 12 `--push` hook.
fn dispatch_record(
    store: &store::Store,
    stdin: &mut impl BufRead,
    args: RecordArgs,
) -> anyhow::Result<i32> {
    let (code, saved) = cmds::cmd_record_inner(
        store,
        stdin,
        args.name,
        args.description.as_deref(),
        &args.tags,
        args.force,
        args.live,
        args.json && !args.push,
    )?;
    if args.push && code == 0 {
        if let Some(saved_name) = saved {
            return sync::after_record_push(store, stdin, &saved_name, args.yes, args.json);
        }
    }
    Ok(code)
}

/// The management commands (import/export/analyze/stats/
/// backup/restore/doctor/alias/completions), dispatched
/// separately like the cloud commands. Returns `None` for the
/// core local commands.
fn dispatch_manage(
    cli: &Cli,
    store: &store::Store,
    stdin: &mut impl BufRead,
) -> Option<anyhow::Result<i32>> {
    Some(match &cli.command {
        Command::Ui => dispatch_ui(store, stdin, cli.yes, cli.json),
        Command::Cache { action } => Ok(match action {
            CacheCommand::List => cache::cmd_cache_list(store, cli.json),
            CacheCommand::Clear => cache::cmd_cache_clear(store, cli.json),
            CacheCommand::Path => cache::cmd_cache_path(store, cli.json),
            CacheCommand::Prune { max_size } => cache::cmd_cache_prune(store, max_size, cli.json),
        }),
        Command::Config { action } => match action {
            ConfigCommand::List => config_cmd::cmd_config_list(store, cli.json),
            ConfigCommand::Get { key } => config_cmd::cmd_config_get(store, key, cli.json),
            ConfigCommand::Set { key, value } => {
                config_cmd::cmd_config_set(store, key, value, cli.json)
            }
        },
        Command::Update { registry, .. } => {
            update::cmd_update_check(store, registry.as_deref(), cli.json)
        }
        Command::SelfCheck { archive, sums } => {
            selfcheck::cmd_self_check(archive.as_deref(), sums.as_deref(), cli.json)
        }
        Command::Import {
            file,
            from_forgenesis,
            from_gist,
            registry,
            name,
            force,
        } => {
            if let Some(url) = from_gist {
                sync::cmd_import_gist(store, stdin, url, registry.as_deref(), cli.json)
            } else {
                dispatch_import(
                    store,
                    file.clone(),
                    *from_forgenesis,
                    name.as_deref(),
                    *force,
                    cli.json,
                )
            }
        }
        Command::Export { name, out } => parity::cmd_export(store, name, out.as_ref()),
        Command::Analyze {
            min_count,
            limit,
            max_len,
            dry,
            file,
        } => parity::cmd_analyze(
            store,
            stdin,
            &parity::AnalyzeArgs {
                file: file.clone(),
                min_count: *min_count,
                max_len: *max_len,
                limit: *limit,
                dry: *dry,
            },
            cli.yes,
            cli.json,
        ),
        Command::Stats { limit, explain } => parity::cmd_stats(store, *limit, *explain, cli.json),
        Command::Backup { name, out } => (|| {
            let path = backup::cmd_backup(store, name.as_deref(), out.as_deref(), cli.json)?;
            if cli.json {
                println!(
                    "{}",
                    serde_json::json!({ "archive": path.display().to_string() })
                );
            }
            Ok(0)
        })(),
        Command::Restore {
            file,
            config,
            force,
        } => dispatch_restore(store, stdin, file.clone(), *config, *force, cli),
        Command::Doctor { topic } => parity::cmd_doctor(store, topic.as_deref(), cli.json),
        Command::Alias { action, shell } => {
            parity::cmd_alias(stdin, action, shell.as_deref(), cli.yes, cli.json)
        }
        Command::Completions { shell } => (|| {
            println!("{}", completions_snippet(*shell)?);
            Ok(0)
        })(),
        _ => return None,
    })
}

/// The colour mode for this process (Peak B9): the `--color`
/// flag wins, then the `color` config key, then `auto`.
fn resolve_color(cli: &Cli, store: &store::Store) -> output::ColorMode {
    cli.color
        .or_else(|| {
            store
                .load_config()
                .ok()
                .and_then(|c| c.color.as_deref().and_then(output::ColorMode::from_config))
        })
        .unwrap_or_default()
}

fn run_cli(cli: Cli, stdin: &mut impl BufRead) -> anyhow::Result<i32> {
    cloud::VERBOSE.store(cli.verbose > 0, std::sync::atomic::Ordering::Relaxed);
    cloud::OFFLINE.store(cli.offline, std::sync::atomic::Ordering::Relaxed);
    let store = match store::Store::open() {
        Ok(store) => {
            output::init(resolve_color(&cli, &store));
            store
        }
        Err(e) => {
            // No store, no config: the flag (or the plain
            // default) still styles the error report.
            output::init(cli.color.unwrap_or_default());
            return Err(e);
        }
    };
    if let Some(result) = dispatch_cloud(&cli, &store, stdin) {
        return result;
    }
    if let Some(result) = dispatch_manage(&cli, &store, stdin) {
        return result;
    }
    if let Some(result) = dispatch_local(&cli, &store, stdin) {
        return result;
    }
    if let Some(result) = dispatch_author(&cli, &store, stdin) {
        return result;
    }
    match cli.command {
        // Trust is matched here because its subcommand enum is
        // not Clone, so it cannot ride the &Cli dispatchers.
        Command::Trust { action, reference } => {
            dispatch_trust(&store, stdin, action, reference, cli.json)
        }
        _ => unreachable!(
            "handled by dispatch_cloud / dispatch_manage / dispatch_local / dispatch_author"
        ),
    }
}

/// Local read/run commands (split out of `run_cli` in Peak B4
/// so every function stays inside the workspace line budget).
fn dispatch_local(
    cli: &Cli,
    store: &store::Store,
    stdin: &mut impl BufRead,
) -> Option<anyhow::Result<i32>> {
    match &cli.command {
        Command::Init => Some(cmds::cmd_init(store, cli.json)),
        Command::Record {
            name,
            description,
            tags,
            force,
            live,
            push,
        } => Some(dispatch_record(
            store,
            stdin,
            RecordArgs {
                name: name.clone(),
                description: description.clone(),
                tags: tags.clone(),
                force: *force,
                live: *live,
                push: *push,
                yes: cli.yes,
                json: cli.json,
            },
        )),
        Command::Run {
            name,
            dry_run,
            step,
            no_cache,
            offline,
            assignments,
        } => Some(cmds::cmd_run(
            store,
            stdin,
            &cmds::RunArgs {
                name: name.clone(),
                assignments: assignments.clone(),
                yes: cli.yes,
                dry_run: *dry_run,
                json: cli.json,
                step: *step,
                no_cache: *no_cache,
                offline: *offline,
            },
        )),
        Command::List {
            tag,
            visibility,
            sort,
            since,
            long,
        } => Some(
            cmds::ListQuery::build(
                tag.clone(),
                visibility.clone(),
                *sort,
                since.as_deref(),
                *long,
            )
            .map(|q| cmds::cmd_list(store, &q, cli.json)),
        ),
        Command::Show { name } => Some(cmds::cmd_show(store, name, cli.json)),
        Command::Search {
            query,
            tag,
            visibility,
            sort,
            since,
            long,
        } => Some(
            cmds::ListQuery::build(
                tag.clone(),
                visibility.clone(),
                *sort,
                since.as_deref(),
                *long,
            )
            .map(|q| cmds::cmd_search(store, query, &q, cli.json)),
        ),
        Command::Find {
            query,
            plain,
            limit,
        } => Some(Ok(cmds::cmd_find(store, query, *plain, *limit, cli.json))),
        _ => None,
    }
}

/// Local authoring commands (the other half of the `run_cli`
/// split).
fn dispatch_author(
    cli: &Cli,
    store: &store::Store,
    stdin: &mut impl BufRead,
) -> Option<anyhow::Result<i32>> {
    match &cli.command {
        Command::Tag { name, action, tags } => {
            Some(cmds::cmd_tag(store, name, action, tags, cli.json))
        }
        Command::Rename { old, new } => Some(cmds::cmd_rename(store, old, new, cli.json)),
        Command::Delete { name } => Some(cmds::cmd_delete(store, stdin, name, cli.yes, cli.json)),
        Command::New { name, script } => Some(cmds::cmd_new(store, stdin, name, *script, cli.json)),
        Command::Lint { name } => Some(cmds::cmd_lint(store, name, cli.json)),
        Command::Edit { name } => Some(if name.contains('/') {
            sync::cmd_edit_cloud(store, stdin, name, cli.yes, cli.json)
        } else {
            cmds::cmd_edit(store, name, cli.json)
        }),
        Command::Parameterize {
            name,
            literals,
            as_names,
        } => Some(dispatch_parameterize(
            store,
            stdin,
            name,
            literals.clone(),
            as_names.clone(),
            cli.yes,
            cli.json,
        )),
        Command::Clone { name, new } => Some(parity::cmd_clone(store, name, new, cli.json)),
        _ => None,
    }
}

/// Render man pages for the whole command tree into `dir`
/// (Step 18): `forgehub --gen-man docs/man`. Hidden from help;
/// used by the docs/release jobs.
fn gen_man(dir: &str) -> std::io::Result<()> {
    fn render(cmd: &clap::Command, prefix: &str, dir: &std::path::Path) -> std::io::Result<()> {
        let man = clap_mangen::Man::new(cmd.clone());
        let file = dir.join(format!("{prefix}.1"));
        let mut buf: Vec<u8> = Vec::new();
        man.render(&mut buf)?;
        std::fs::write(&file, buf)?;
        for sub in cmd.get_subcommands() {
            if sub.get_name() != "help" {
                render(sub, &format!("{prefix}-{}", sub.get_name()), dir)?;
            }
        }
        Ok(())
    }
    let dir_path = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir_path)?;
    render(
        &<Cli as clap::CommandFactory>::command(),
        "forgehub",
        &dir_path,
    )
}

/// Locate the index of the first positional command token after leading global flags.
fn find_first_command_pos(raw: &[String]) -> Option<usize> {
    let mut i = 0;
    while i < raw.len() {
        let arg = raw[i].as_str();
        if arg == "--" {
            return None;
        }
        if arg == "--color" {
            i += 2;
            continue;
        }
        if arg == "-h" || arg == "--help" || arg == "-V" || arg == "--version" {
            return None;
        }
        if arg.starts_with("--color=")
            || arg == "--json"
            || arg == "-y"
            || arg == "--yes"
            || arg == "--offline"
            || (arg.starts_with('-') && arg[1..].bytes().all(|b| b == b'v') && arg.len() > 1)
            || arg == "--verbose"
        {
            i += 1;
            continue;
        }
        if arg.starts_with('-') {
            return None;
        }
        return Some(i);
    }
    None
}

fn main() -> ExitCode {
    // Man-page generation hook (docs tooling, not a user command).
    let cli_args: Vec<String> = std::env::args().collect();
    if let Some(pos) = cli_args.iter().position(|a| a == "--gen-man") {
        let dir = cli_args.get(pos + 1).map_or("docs/man", String::as_str);
        match gen_man(dir) {
            Ok(()) => return ExitCode::from(0),
            Err(e) => {
                eprintln!("forgehub: --gen-man failed: {e}");
                return ExitCode::from(1);
            }
        }
    }
    // Dynamic shell completion (clap_complete env protocol). When
    // COMPLETE is set by a shell integration this handles the request
    // and exits; otherwise it returns immediately.
    clap_complete::CompleteEnv::with_factory(<Cli as clap::CommandFactory>::command).complete();

    // Help topics (Peak B2): `fg help <topic>` for concepts, not
    // commands. Intercepted before clap so a topic can never
    // shadow a subcommand - every topic name is a non-command,
    // and clap still owns `fg help <command>`.
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    if raw_args.len() == 2 && raw_args[0] == "help" {
        if let Some(text) = topics::topic(&raw_args[1]) {
            println!("{text}");
            return ExitCode::from(0);
        }
    }

    // Shorthand: `fg <name> [KEY=value…]` means `fg run <name> …` when
    // the first command word (after any leading global flags) is not a
    // known subcommand (spec-cli §6 step 1: subcommands always win).
    let raw: Vec<String> = raw_args;
    let prog = std::env::args().next().unwrap_or_else(|| "forgehub".into());
    let mut argv: Vec<String> = vec![prog];
    if let Some(cmd_pos) = find_first_command_pos(&raw) {
        let first = &raw[cmd_pos];
        if KNOWN_COMMANDS.contains(&first.as_str()) {
            argv.extend(raw);
        } else {
            argv.extend_from_slice(&raw[..cmd_pos]);
            argv.push("run".to_string());
            argv.extend_from_slice(&raw[cmd_pos..]);
        }
    } else {
        argv.extend(raw);
    }

    let cli = match Cli::try_parse_from(&argv) {
        Ok(c) => c,
        Err(e) => {
            // clap handles --help/--version and usage errors itself.
            e.exit();
        }
    };
    let json = cli.json;
    let stdin = std::io::stdin();
    let mut lock = stdin.lock();
    // Peak B8: a closed output pipe (`fg list | head -1`,
    // `fg diff | grep -q`) panics inside println! with "failed
    // printing to stdout". That is a normal end of a pipeline,
    // not a crash - keep the panic hook silent for exactly that
    // payload, catch it, and exit successfully and quietly.
    // Every other panic keeps the stock hook and propagates.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let is_pipe = info
            .payload()
            .downcast_ref::<&str>()
            .is_some_and(|s| s.contains("failed printing to stdout"))
            || info
                .payload()
                .downcast_ref::<String>()
                .is_some_and(|s| s.contains("failed printing to stdout"));
        if !is_pipe {
            default_hook(info);
        }
    }));
    let outcome =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_cli(cli, &mut lock)));
    match outcome {
        Ok(Ok(code)) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Ok(Err(err)) => {
            let (text, code) = exit::render_error(&err, json, output::style());
            eprintln!("{text}");
            ExitCode::from(code)
        }
        Err(payload) => {
            let is_pipe = payload
                .downcast_ref::<&str>()
                .is_some_and(|s| s.contains("failed printing to stdout"))
                || payload
                    .downcast_ref::<String>()
                    .is_some_and(|s| s.contains("failed printing to stdout"));
            if is_pipe {
                ExitCode::from(0)
            } else {
                std::panic::resume_unwind(payload);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_string_is_not_empty() {
        assert_ne!(env!("CARGO_PKG_VERSION"), "");
    }

    #[test]
    fn merge_candidates_unions_sorts_and_filters() {
        let locals = vec!["deploy".to_string(), "docker-up".to_string()];
        let cached = vec![
            "alice/deploy".to_string(),
            "bob/docker-up".to_string(),
            "alice/deploy".to_string(),
        ];
        assert_eq!(
            super::merge_candidates(locals.clone(), cached.clone(), ""),
            vec!["alice/deploy", "bob/docker-up", "deploy", "docker-up"]
        );
        assert_eq!(
            super::merge_candidates(locals.clone(), cached.clone(), "do"),
            vec!["docker-up"]
        );
        assert_eq!(
            super::merge_candidates(locals, cached, "alice/"),
            vec!["alice/deploy"]
        );
    }

    #[test]
    fn known_commands_cover_step4_set() {
        for cmd in [
            "run", "init", "record", "list", "show", "search", "tag", "rename", "delete", "edit",
        ] {
            assert!(super::KNOWN_COMMANDS.contains(&cmd), "{cmd}");
        }
    }
}
