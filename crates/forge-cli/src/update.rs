//! `forgehub update --check` (Step 18): ask the registry's
//! `/version` (or GitHub releases) whether a newer `ForgeHub`
//! exists. It NEVER downloads or replaces anything - it
//! prints where to get the upgrade.

use anyhow::Result;

use crate::cloud::ApiClient;
use crate::exit::CliError;
use crate::store::Store;

/// The outcome of an update check.
#[derive(Debug, PartialEq)]
pub enum UpdateStatus {
    /// The running version is the newest known.
    Latest,
    /// No binary releases are published anywhere (GitHub
    /// answered 404): upgrade by rebuilding from source.
    NoReleases,
    /// A newer version exists.
    Available {
        latest: String,
        /// Where to get it.
        source: String,
    },
}

/// Compare dotted versions numerically (`0.10.0` > `0.9.9`, and
/// `0.1.0` > `0.1.0-alpha`).
pub fn version_newer(latest: &str, current: &str) -> bool {
    fn split_ver(v: &str) -> (Vec<u64>, bool) {
        let trimmed = v.trim_start_matches('v');
        let (core, pre) = match trimmed.split_once('-') {
            Some((c, p)) => (c, !p.is_empty()),
            None => (trimmed, false),
        };
        let parts = core
            .split('.')
            .map(|seg| seg.parse().unwrap_or(0))
            .collect();
        (parts, pre)
    }
    let ((l, l_pre), (c, c_pre)) = (split_ver(latest), split_ver(current));
    for i in 0..l.len().max(c.len()) {
        let (a, b) = (
            l.get(i).copied().unwrap_or(0),
            c.get(i).copied().unwrap_or(0),
        );
        if a != b {
            return a > b;
        }
    }
    !l_pre && c_pre
}

/// Query a registry's `/api/v1/version` (answers
/// `{"version": "x.y.z"}`).
pub fn check_version_endpoint(registry: &str) -> Result<Option<String>> {
    let client = ApiClient::new(registry)?;
    let (_, body, _) = client.get("/version", None)?;
    Ok(body["version"].as_str().map(str::to_string))
}

/// Query GitHub's latest-release API for the `ForgeHub` repo.
/// `api_base` is a parameter so tests can point it at a fake
/// server.
pub fn check_github(api_base: &str) -> Result<Option<String>> {
    let http = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent(concat!("forgehub/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let resp = http
        .get(format!(
            "{}/repos/aotlover9-base-eth/forgehub/releases/latest",
            api_base.trim_end_matches('/')
        ))
        .header("accept", "application/vnd.github+json")
        .send()?;
    // 404 = the repository has no published releases.
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let body: serde_json::Value = resp.error_for_status()?.json()?;
    Ok(body["tag_name"].as_str().map(str::to_string))
}

/// The check itself: registry first (it is the deployment's
/// own source of truth), GitHub as a fallback.
pub fn run_check(store: &Store, registry_flag: Option<&str>) -> Result<UpdateStatus> {
    if crate::cloud::OFFLINE.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(CliError::failure(
            "forgehub: offline mode (--offline) - update check needs the network\n  fix: re-run without --offline",
        )
        .into());
    }
    let current = env!("CARGO_PKG_VERSION");
    // 1. The configured registry, if any.
    if let Ok(Some(registry)) = crate::cloud::resolve_registry(store, registry_flag) {
        if let Ok(Some(latest)) = check_version_endpoint(&registry) {
            return Ok(if version_newer(&latest, current) {
                UpdateStatus::Available {
                    latest,
                    source: format!("{registry} (registry version)"),
                }
            } else {
                UpdateStatus::Latest
            });
        }
    }
    // 2. GitHub releases (FORGEHUB_GITHUB_API overrides the
    // API base, for mirrors and tests).
    let api_base = std::env::var("FORGEHUB_GITHUB_API")
        .unwrap_or_else(|_| "https://api.github.com".to_string());
    match check_github(&api_base) {
        Ok(Some(latest)) => Ok(if version_newer(&latest, current) {
            UpdateStatus::Available {
                latest: latest.clone(),
                source: format!(
                    "https://github.com/aotlover9-base-eth/forgehub/releases/tag/{latest}"
                ),
            }
        } else {
            UpdateStatus::Latest
        }),
        Ok(None) => Ok(UpdateStatus::NoReleases),
        Err(_) => Err(CliError::failure(
            "forgehub: could not check for updates\n  what: neither the registry nor GitHub answered\n  fix: check your connection, or pull the latest source from https://github.com/aotlover9-base-eth/forgehub",
        )
        .into()),
    }
}

/// `fg update --check`.
pub fn cmd_update_check(store: &Store, registry_flag: Option<&str>, json: bool) -> Result<i32> {
    let current = env!("CARGO_PKG_VERSION");
    match run_check(store, registry_flag)? {
        UpdateStatus::Latest => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "current": current, "latest": current, "update_available": false })
                );
            } else {
                println!("forgehub {current} - you are on the latest known version.");
            }
            Ok(0)
        }
        UpdateStatus::NoReleases => {
            let how = "git pull && cargo install --locked --path crates/forge-cli --force";
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "current": current, "latest": null, "update_available": false, "releases": false, "update_from_source": how })
                );
            } else {
                println!("forgehub {current} - no binary releases are published.");
                println!("  to update, rebuild from source: {how}");
            }
            Ok(0)
        }
        UpdateStatus::Available { latest, source } => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "current": current, "latest": latest, "update_available": true, "source": source })
                );
            } else {
                println!("forgehub {latest} is available (you run {current}).");
                println!("  get it: {source}");
                println!("  this command never updates anything itself.");
            }
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison_is_numeric() {
        assert!(version_newer("0.10.0", "0.9.9"));
        assert!(version_newer("v1.0.0", "0.9.9"));
        assert!(!version_newer("0.1.0", "0.1.0"));
        assert!(!version_newer("0.1.0", "0.2.0"));
        assert!(version_newer("0.1.1", "0.1.0"));
    }
}
