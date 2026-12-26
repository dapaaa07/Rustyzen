use crate::types::{APP_VERSION, RELEASES_API_URL};
use serde::Deserialize;
use std::sync::OnceLock;
use ureq::Agent;
use ureq::tls::{TlsConfig, TlsProvider};

fn http_agent() -> &'static Agent {
    static AGENT: OnceLock<Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .build();
        Agent::config_builder()
            .tls_config(tls)
            .build()
            .into()
    })
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
}

fn parse_semver_tuple(v: &str) -> Option<(u64, u64, u64)> {
    let clean = v.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = clean.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn check_newer_release() -> Result<bool, String> {
    let releases: Vec<GitHubRelease> = http_agent()
        .get(RELEASES_API_URL)
        .header("User-Agent", &format!("Rustyzen/{APP_VERSION}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?
        .into_body()
        .read_json()
        .map_err(|e| e.to_string())?;

    let Some(latest) = releases.iter().find(|r| !r.draft) else {
        return Ok(false);
    };
    let cur = parse_semver_tuple(APP_VERSION).unwrap_or((0, 1, 0));
    let remote = parse_semver_tuple(&latest.tag_name)
        .ok_or_else(|| "Invalid remote version".to_string())?;
    Ok(cur < remote)
}
