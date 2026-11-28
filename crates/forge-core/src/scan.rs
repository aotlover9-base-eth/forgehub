//! Secret scanning (ADR 0007): known token formats, credential
//! assignments, and high-entropy values in assignment context.
//!
//! Findings carry a kind and a 1-based line number - **never the matched
//! value**, so findings are safe to show, log and return from the API.
//! The scanner is deliberately conservative about free-floating entropy:
//! command lines are full of hashes and ids that are not secrets, so
//! entropy is only considered in assignment context, and pure-hex values
//! (checksums, git SHAs) are never flagged for entropy.

use regex::Regex;
use std::sync::OnceLock;

/// The kind of secret a finding reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    /// `-----BEGIN … PRIVATE KEY-----`
    PrivateKey,
    /// AWS access key id (`AKIA…` / `ASIA…`).
    AwsAccessKey,
    /// GitHub token (`ghp_…`, `github_pat_…`, …).
    GitHubToken,
    /// GitLab personal access token (`glpat-…`).
    GitLabToken,
    /// Slack token (`xox[baprs]-…`).
    SlackToken,
    /// Stripe live secret key (`sk_live_…` / `rk_live_…`).
    StripeSecretKey,
    /// `Authorization: Bearer <token>` with a token-shaped value.
    BearerToken,
    /// A password given as a literal (the flag form or an assignment).
    PasswordLiteral,
    /// A secret-named assignment (`TOKEN=…`, `API_KEY=…`, …) with a
    /// literal value.
    SecretAssignment,
    /// A high-entropy value in assignment context.
    HighEntropyAssignment,
}

impl SecretKind {
    /// Stable machine name (API, CLI output).
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            SecretKind::PrivateKey => "private_key",
            SecretKind::AwsAccessKey => "aws_access_key",
            SecretKind::GitHubToken => "github_token",
            SecretKind::GitLabToken => "gitlab_token",
            SecretKind::SlackToken => "slack_token",
            SecretKind::StripeSecretKey => "stripe_secret_key",
            SecretKind::BearerToken => "bearer_token",
            SecretKind::PasswordLiteral => "password_literal",
            SecretKind::SecretAssignment => "secret_assignment",
            SecretKind::HighEntropyAssignment => "high_entropy_assignment",
        }
    }
}

/// One finding: what kind of secret, on which 1-based line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    /// Kind of secret detected.
    pub kind: SecretKind,
    /// 1-based line number in the scanned text.
    pub line: usize,
}

struct Patterns {
    private_key: Regex,
    aws: Regex,
    github: Regex,
    gitlab: Regex,
    slack: Regex,
    stripe: Regex,
    bearer: Regex,
    password: Regex,
    assignment: Regex,
}

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| Patterns {
        private_key: Regex::new(r"-----BEGIN (?:[A-Z0-9 ]+ )?PRIVATE KEY-----")
            .expect("static regex"),
        aws: Regex::new(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b").expect("static regex"),
        github: Regex::new(
            r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{30,}\b|\bgithub_pat_[A-Za-z0-9_]{20,}\b",
        )
        .expect("static regex"),
        gitlab: Regex::new(r"\bglpat-[A-Za-z0-9_-]{20,}\b").expect("static regex"),
        slack: Regex::new(r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b").expect("static regex"),
        stripe: Regex::new(r"\b(?:sk|rk)_live_[A-Za-z0-9]{16,}\b").expect("static regex"),
        bearer: Regex::new(r"(?i)\bBearer\s+([A-Za-z0-9._~+/=-]{16,})").expect("static regex"),
        password: Regex::new(
            r#"(?i)((?:--password[=\s]+|--passwd[=\s]+|\bpassword\s*[=:]\s*|\bpasswd\s*[=:]\s*))("[^"]*"|'[^']*'|\S+)"#,
        )
        .expect("static regex"),
        assignment: Regex::new(
            r#"(?m)(^|[\s;|&])([A-Za-z_][A-Za-z0-9_.-]*)\s*=\s*("[^"]*"|'[^']*'|[^\s;|&]+)"#,
        )
        .expect("static regex"),
    })
}

/// Is this value a placeholder rather than a literal secret?
/// (`{{VAR}}`, `$VAR`, `${VAR}`, `xxxx`, `****`, `<...>`, `changeme`, …)
fn is_placeholder(value: &str) -> bool {
    let v = value.trim().trim_matches('"').trim_matches('\'');
    if v.is_empty() {
        return true;
    }
    if v.contains("{{") && v.contains("}}") {
        let stripped = strip_template_placeholders(v);
        if stripped.is_empty()
            || (!is_high_entropy_token(&stripped)
                && stripped.split_whitespace().all(|w| w.len() < 12))
        {
            return true;
        }
    }
    let lower = v.to_lowercase();
    v.starts_with("{{")
        || v.starts_with('$')
        || v.starts_with('<')
        || lower.starts_with("your-")
        || lower.starts_with("your_")
        || matches!(
            lower.as_str(),
            "changeme"
                | "change-me"
                | "example"
                | "placeholder"
                | "redacted"
                | "password"
                | "secret"
                | "token"
                | "none"
                | "null"
        )
        || v.chars()
            .all(|c| c == 'x' || c == 'X' || c == '*' || c == '.')
}

fn strip_template_placeholders(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut rest = v;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        if let Some(end) = rest[start + 2..].find("}}") {
            rest = &rest[start + 2 + end + 2..];
        } else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

fn is_code_shaped(value: &str) -> bool {
    value.contains(['(', ')', ',']) || value.contains("::")
}

fn password_boundary_matched(key_lower: &str) -> bool {
    for kw in ["password", "passwd"] {
        for (idx, _) in key_lower.match_indices(kw) {
            let prev_word = idx > 0
                && key_lower[..idx]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
            if !prev_word {
                return true;
            }
        }
    }
    false
}

fn is_secret_named(key: &str) -> bool {
    let k = key.to_lowercase();
    k.contains("secret")
        || k.contains("password")
        || k.contains("passwd")
        || k.contains("api_key")
        || k.contains("apikey")
        || k.contains("api-key")
        || k.ends_with("_key")
        // `token`/`auth` must be whole name segments: `tokenize`,
        // `tokens` and `author` are not secret names.
        || has_name_segment(&k, "token")
        || has_name_segment(&k, "auth")
}

/// True when `segment` appears in `key` as a whole word, splitting
/// on `_`, `-` and other non-alphanumeric separators.
fn has_name_segment(key: &str, segment: &str) -> bool {
    key.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|part| part == segment)
}

// Counts are bounded by the maximum line length (8,192 bytes), far
// below f64's exact-integer range, so the casts lose nothing.
#[allow(clippy::cast_precision_loss)]
fn shannon_entropy(value: &str) -> f64 {
    let mut counts = [0usize; 256];
    for b in value.bytes() {
        counts[b as usize] += 1;
    }
    let len = value.len() as f64;
    let mut entropy = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len;
            entropy -= p * p.log2();
        }
    }
    entropy
}

fn is_pure_hex(value: &str) -> bool {
    value.len() >= 16 && value.chars().all(|c| c.is_ascii_hexdigit())
}

/// Could this value be a token at all? Tokens use a restricted charset
/// (base64/base64url/hex plus `. _ ~ + / = -`). Prose (spaces, commas)
/// and code expressions (brackets, parens, quotes) are never tokens -
/// without this rule the entropy check false-positives on both.
fn has_token_charset(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '~' | '+' | '/' | '=' | '-')
        })
}

/// The shared high-entropy test: long enough, token charset, not pure
/// hex, mixed character classes, entropy above threshold.
fn is_high_entropy_token(value: &str) -> bool {
    value.len() >= 20
        && has_token_charset(value)
        && !is_pure_hex(value)
        && looks_like_token_value(value)
        && shannon_entropy(value) >= 4.2
}

fn looks_like_token_value(value: &str) -> bool {
    // At least two of the three character classes: mixed classes are
    // what separate a token from a word or a version string.
    let classes = [
        value.chars().any(|c| c.is_ascii_lowercase()),
        value.chars().any(|c| c.is_ascii_uppercase()),
        value.chars().any(|c| c.is_ascii_digit()),
    ];
    classes.iter().filter(|&&b| b).count() >= 2
}

/// Scan text for secrets. Returns findings sorted by line; a line can
/// produce more than one finding (different kinds).
#[must_use]
pub fn scan(text: &str) -> Vec<Finding> {
    let p = patterns();
    let mut findings = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let mut push = |kind: SecretKind| {
            let f = Finding {
                kind,
                line: line_no,
            };
            if !findings.contains(&f) {
                findings.push(f);
            }
        };
        if p.private_key.is_match(line) {
            push(SecretKind::PrivateKey);
        }
        if p.aws.is_match(line) {
            push(SecretKind::AwsAccessKey);
        }
        if p.github.is_match(line) {
            push(SecretKind::GitHubToken);
        }
        if p.gitlab.is_match(line) {
            push(SecretKind::GitLabToken);
        }
        if p.slack.is_match(line) {
            push(SecretKind::SlackToken);
        }
        if p.stripe.is_match(line) {
            push(SecretKind::StripeSecretKey);
        }
        for cap in p.bearer.captures_iter(line) {
            let token = &cap[1];
            if !is_placeholder(token) && looks_like_token_value(token) {
                push(SecretKind::BearerToken);
            }
        }
        for cap in p.password.captures_iter(line) {
            let value = cap[2].trim_matches('"').trim_matches('\'');
            if !is_placeholder(value) && !is_code_shaped(value) {
                push(SecretKind::PasswordLiteral);
            }
        }
        for cap in p.assignment.captures_iter(line) {
            let key = &cap[2];
            let raw_value = &cap[3];
            let value = raw_value.trim_matches('"').trim_matches('\'');
            if is_placeholder(value) || is_code_shaped(value) {
                continue;
            }
            let key_lower = key.to_lowercase();
            // Standalone password/passwd assignments are already caught
            // by `p.password` above; prefixed forms like `DB_PASSWORD=`
            // or `ADMIN_PASSWD=` are not matched by `\bpassword`.
            if password_boundary_matched(&key_lower) {
                continue;
            }
            if is_secret_named(key) && value.len() >= 6 {
                push(SecretKind::SecretAssignment);
            } else if is_high_entropy_token(value) {
                push(SecretKind::HighEntropyAssignment);
            }
        }
    }
    findings
}

/// Scan every command/script line of a snippet, plus environment maps,
/// parameter defaults, and step `if.shell` conditions.
#[must_use]
pub fn scan_snippet(snippet: &crate::model::Snippet) -> Vec<Finding> {
    let mut out = Vec::new();
    let cmds = snippet.all_command_texts();
    for (i, text) in cmds.iter().enumerate() {
        for mut f in scan(text) {
            f.line = i + 1;
            out.push(f);
        }
    }
    let meta_line = cmds.len().max(1);
    for (k, v) in &snippet.env {
        for mut f in scan(&format!("{k}={v}")) {
            f.line = meta_line;
            if !out.contains(&f) {
                out.push(f);
            }
        }
    }
    for (k, spec) in &snippet.variables {
        if let Some(default) = spec.resolve().default {
            for mut f in scan(&format!("{k}={default}")) {
                f.line = meta_line;
                if !out.contains(&f) {
                    out.push(f);
                }
            }
        }
    }
    for (i, step) in snippet
        .resolved_steps()
        .iter()
        .chain(snippet.always_steps().iter())
        .enumerate()
    {
        let step_line = (i + 1).min(meta_line);
        for (k, v) in &step.env {
            for mut f in scan(&format!("{k}={v}")) {
                f.line = step_line;
                if !out.contains(&f) {
                    out.push(f);
                }
            }
        }
        if let Some(cond) = &step.condition {
            if let Some(shell) = &cond.shell {
                for mut f in scan(shell) {
                    f.line = step_line;
                    if !out.contains(&f) {
                        out.push(f);
                    }
                }
            }
        }
    }
    out
}

/// Replace detected secret values with `REDACTED`, keeping the line
/// structure intact. Used by the recorder to offer a cleaned history.
///
/// # Examples
/// ```
/// let token = "aB3".repeat(10);
/// let dirty = format!("curl -H 'Authorization: Bearer {token}' https://example.com");
/// let clean = forge_core::scan::redact(&dirty);
/// assert!(clean.contains("REDACTED"));
/// assert!(!clean.contains(&token));
/// ```
#[must_use]
pub fn redact(text: &str) -> String {
    let p = patterns();
    let mut out = text.to_string();
    for re in [
        &p.private_key,
        &p.aws,
        &p.github,
        &p.gitlab,
        &p.slack,
        &p.stripe,
    ] {
        out = re.replace_all(&out, "REDACTED").into_owned();
    }
    out = p
        .bearer
        .replace_all(&out, |caps: &regex::Captures| {
            if is_placeholder(&caps[1]) || !looks_like_token_value(&caps[1]) {
                caps[0].to_string()
            } else {
                "Bearer REDACTED".to_string()
            }
        })
        .into_owned();
    out = p
        .password
        .replace_all(&out, |caps: &regex::Captures| {
            let value = caps[2].trim_matches('"').trim_matches('\'');
            if is_placeholder(value) || is_code_shaped(value) {
                caps[0].to_string()
            } else {
                format!("{}REDACTED", &caps[1])
            }
        })
        .into_owned();
    out = p
        .assignment
        .replace_all(&out, |caps: &regex::Captures| {
            let sep = &caps[1];
            let key = &caps[2];
            let value = caps[3].trim_matches('"').trim_matches('\'');
            let flagged = !is_placeholder(value)
                && !is_code_shaped(value)
                && ((is_secret_named(key) && value.len() >= 6) || is_high_entropy_token(value));
            if flagged {
                format!("{sep}{key}=REDACTED")
            } else {
                caps[0].to_string()
            }
        })
        .into_owned();
    out
}
