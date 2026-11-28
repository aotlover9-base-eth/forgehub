//! `fg history` and `fg rollback` (Peak C3): cloud version
//! history, and rolling a snippet back by publishing an old
//! version's content as a NEW version. History is never
//! rewritten - versions are immutable, a rollback is just
//! another version whose body happens to be an older one.
//!
//! Local-only snippets have no version history (they are
//! files); both commands say so plainly instead of failing
//! mysteriously.

use std::io::BufRead;

use anyhow::Result;
use serde_json::{json, Value};

use crate::cmds::escape_display;
use crate::exit::CliError;
use crate::output as out;
use crate::store::Store;
use crate::sync::{api_fail, render_diff, session, url_encode, Session};

/// Split a reference: `name` (own) or `owner/name`.
fn split_ref(refr: &str, own_username: &str) -> (String, String) {
    match refr.split_once('/') {
        Some((owner, name)) => (owner.to_string(), name.to_string()),
        None => (own_username.to_string(), refr.to_string()),
    }
}

fn local_note(name: &str, json_out: bool) -> i32 {
    if json_out {
        println!(
            "{}",
            json!({
                "local": true,
                "name": name,
                "versions": [],
            })
        );
        return 0;
    }
    println!(
        "`{}` is a local snippet - local files have no version history.",
        escape_display(name)
    );
    println!(
        "  tip: `fg push {}` starts its cloud history; after that, `fg history {}` works.",
        escape_display(name),
        escape_display(name)
    );
    0
}

fn snippet_path(owner: &str, name: &str) -> String {
    format!("/snippets/{owner}/{name}")
}

/// GET a snippet's JSON (latest version view), mapping errors
/// the house way.
fn fetch_snippet(sess: &Session, owner: &str, name: &str) -> Result<Value> {
    let (_, body, _) = sess
        .client
        .get(&snippet_path(owner, name), Some(&sess.entry.token))
        .map_err(|e| api_fail(&e, &sess.entry.token))?;
    Ok(body)
}

fn fetch_versions(sess: &Session, owner: &str, name: &str, limit: u32) -> Result<Vec<Value>> {
    let target = usize::try_from(limit).unwrap_or(usize::MAX).max(1);
    let mut versions: Vec<Value> = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for _ in 0..50 {
        let rem = target.saturating_sub(versions.len());
        if rem == 0 {
            break;
        }
        let page_limit = rem.min(100);
        let mut path = format!("{}/versions?limit={page_limit}", snippet_path(owner, name));
        if let Some(c) = &cursor {
            path.push_str("&cursor=");
            path.push_str(&url_encode(c));
        }
        let (_, body, _) = sess
            .client
            .get(&path, Some(&sess.entry.token))
            .map_err(|e| api_fail(&e, &sess.entry.token))?;
        let page = body["versions"].as_array().cloned().unwrap_or_default();
        let page_empty = page.is_empty();
        versions.extend(page);
        if versions.len() >= target || page_empty {
            break;
        }
        match body["next_cursor"].as_str().filter(|s| !s.is_empty()) {
            Some(c) if seen.insert(c.to_string()) => cursor = Some(c.to_string()),
            _ => break,
        }
    }
    versions.truncate(target);
    Ok(versions)
}

/// `fg history <ref>`: the version list of a cloud snippet.
pub fn cmd_history(
    store: &Store,
    stdin: &mut impl BufRead,
    refr: &str,
    registry: Option<&str>,
    json_out: bool,
    limit: u32,
) -> Result<i32> {
    let sess = match session(store, stdin, registry) {
        Ok(s) => s,
        Err(e) => {
            // Logged out: a local snippet of this name gets the
            // honest explanation instead of an auth error.
            if !refr.contains('/') && store.exists(refr) {
                return Ok(local_note(refr, json_out));
            }
            return Err(e);
        }
    };
    let (owner, name) = split_ref(refr, &sess.username);
    // Existence (and read access) first, so a local-only name
    // gets the note rather than a bare 404.
    match fetch_snippet(&sess, &owner, &name) {
        Ok(_) => {}
        Err(e) => {
            if crate::exit::code_of(&e) == 3 && !refr.contains('/') && store.exists(&name) {
                return Ok(local_note(&name, json_out));
            }
            return Err(e);
        }
    }
    let versions = fetch_versions(&sess, &owner, &name, limit)?;
    if json_out {
        println!(
            "{}",
            serde_json::to_string_pretty(&versions).unwrap_or_default()
        );
        return Ok(0);
    }
    println!(
        "history of {}/{} (by {}; newest first):",
        escape_display(&owner),
        escape_display(&name),
        escape_display(&owner)
    );
    if versions.is_empty() {
        println!("  (no versions yet)");
        return Ok(0);
    }
    for (i, v) in versions.iter().enumerate() {
        let when = v["created_at"]
            .as_str()
            .unwrap_or_default()
            .replace('T', " ");
        let when = escape_display(when.get(..16).unwrap_or(&when));
        let short_hash = escape_display(v["short_hash"].as_str().unwrap_or_default());
        let message = escape_display(v["message"].as_str().unwrap_or_default());
        let current = if i == 0 { " (current)" } else { "" };
        if message.is_empty() {
            println!(
                "  v{}  {}  {}{}",
                v["version"].as_i64().unwrap_or_default(),
                when,
                short_hash,
                current
            );
        } else {
            println!(
                "  v{}  {}  {}  {}{}",
                v["version"].as_i64().unwrap_or_default(),
                when,
                short_hash,
                message,
                current
            );
        }
    }
    Ok(0)
}

/// `fg rollback <ref> <version>`: publish the target version's
/// content as a new version, after showing the diff and asking.
pub fn cmd_rollback(
    store: &Store,
    stdin: &mut impl BufRead,
    refr: &str,
    version: i64,
    registry: Option<&str>,
    yes: bool,
    json_out: bool,
) -> Result<i32> {
    let sess = session(store, stdin, registry)?;
    let (owner, name) = split_ref(refr, &sess.username);
    if owner != sess.username {
        return Err(CliError::failure(format!(
            "forgehub: cannot roll back {owner}/{name}\n  what: rollback publishes a new version, and only the owner can publish\n  fix: roll back your own snippets (see `fg history`)"
        ))
        .into());
    }
    let latest = fetch_snippet(&sess, &owner, &name)?;
    let latest_version = latest["version"].as_i64().unwrap_or_default();
    let latest_hash = latest["hash"].as_str().unwrap_or_default().to_string();
    let (_, target, _) = sess
        .client
        .get(
            &format!("{}/versions/{version}", snippet_path(&owner, &name)),
            Some(&sess.entry.token),
        )
        .map_err(|e| api_fail(&e, &sess.entry.token))?;
    let target_hash = target["hash"].as_str().unwrap_or_default().to_string();
    if target_hash == latest_hash {
        if json_out {
            println!(
                "{}",
                json!({
                    "owner": owner,
                    "name": name,
                    "version": latest_version,
                    "rolled_back_to": version,
                    "unchanged": true,
                })
            );
        } else {
            println!(
                "{}",
                out::style().success(&format!(
                    "{}/{} is already at v{version}'s content - nothing to roll back",
                    escape_display(&owner),
                    escape_display(&name)
                ))
            );
        }
        return Ok(0);
    }
    // Show exactly what would change (current -> target).
    let (_, diff_body, _) = sess
        .client
        .get(
            &format!(
                "{}/diff?from={latest_version}&to={version}",
                snippet_path(&owner, &name)
            ),
            Some(&sess.entry.token),
        )
        .map_err(|e| api_fail(&e, &sess.entry.token))?;
    publish_rollback(
        &sess,
        stdin,
        &owner,
        &name,
        latest_version,
        version,
        &target,
        diff_body["diff"].as_str(),
        yes,
        json_out,
    )
}

#[allow(clippy::too_many_arguments)]
fn publish_rollback(
    sess: &Session,
    stdin: &mut impl BufRead,
    owner: &str,
    name: &str,
    latest_version: i64,
    version: i64,
    target: &Value,
    diff: Option<&str>,
    yes: bool,
    json_out: bool,
) -> Result<i32> {
    if !json_out {
        println!(
            "Roll back {}/{} from v{latest_version} to the content of v{version}?",
            escape_display(owner),
            escape_display(name)
        );
        println!(
            "  this publishes a NEW version (v{}) with v{version}'s content; history is not rewritten.",
            latest_version + 1
        );
        if let Some(diff) = diff {
            for line in render_diff(diff, out::style()) {
                println!("{line}");
            }
        }
    }
    if !yes {
        if !crate::prompt::stdin_is_tty() {
            return Err(CliError::refused(
                "forgehub: not confirmed\n  what: rollback needs confirmation and there is no terminal\n  fix: pass --yes (-y) if you have reviewed the diff",
            )
            .into());
        }
        if !crate::prompt::ask_yes_no(stdin, "Publish the rollback?") {
            if !json_out {
                println!("not rolled back");
            }
            return Ok(2);
        }
    }
    let body = target["body"].as_str().unwrap_or_default().to_string();
    let (_, resp, _) = sess
        .client
        .request(
            "PUT",
            &snippet_path(owner, name),
            Some(&json!({
                "name": name,
                "body": body,
                "message": format!("Rollback to v{version}"),
            })),
            Some(&sess.entry.token),
            &[("If-Match", &format!("\"{latest_version}\""))],
        )
        .map_err(|e| api_fail(&e, &sess.entry.token))?;
    let new_version = resp["version"].as_i64().unwrap_or(latest_version + 1);
    if json_out {
        println!(
            "{}",
            json!({
                "owner": owner,
                "name": name,
                "from_version": latest_version,
                "rolled_back_to": version,
                "version": new_version,
                "hash": resp["hash"],
            })
        );
    } else {
        println!(
            "{}",
            out::style().success(&format!(
                "rolled back {}/{}: v{latest_version} -> v{new_version} (content of v{version})",
                escape_display(owner),
                escape_display(name)
            ))
        );
    }
    Ok(0)
}
