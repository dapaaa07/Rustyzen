use crate::types::{APP_VERSION, RELEASES_API_URL, ReleaseInfo};
use serde::Deserialize;
use std::fs;
use std::io::Write;
use std::process::Command;
use std::sync::OnceLock;
use ureq::Agent;
use ureq::tls::{TlsConfig, TlsProvider};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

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
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

pub fn parse_semver_tuple(v: &str) -> Option<(u64, u64, u64)> {
    let clean = v.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = clean.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn check_newer_release() -> Result<Option<ReleaseInfo>, String> {
    let releases: Vec<GitHubRelease> = http_agent()
        .get(RELEASES_API_URL)
        .header("User-Agent", &format!("Rustyzen/{APP_VERSION}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?
        .into_body()
        .read_json()
        .map_err(|e| e.to_string())?;

    let Some(latest) = releases.into_iter().find(|r| !r.draft && !r.prerelease) else {
        return Ok(None);
    };

    let cur = parse_semver_tuple(APP_VERSION).unwrap_or((0, 1, 1));
    let remote = parse_semver_tuple(&latest.tag_name)
        .ok_or_else(|| "Invalid remote version".to_string())?;

    if cur < remote {
        let download_url = latest
            .assets
            .into_iter()
            .find(|a| a.name.to_lowercase().ends_with(".zip"))
            .map(|a| a.browser_download_url);

        Ok(Some(ReleaseInfo {
            tag_name: latest.tag_name,
            name: latest.name,
            body: latest.body,
            html_url: latest.html_url,
            download_url,
        }))
    } else {
        Ok(None)
    }
}

pub fn download_and_apply_update(download_url: &str) -> Result<(), String> {
    let temp_dir = std::env::temp_dir().join("rustyzen_update");
    let _ = fs::remove_dir_all(&temp_dir);
    let extract_dir = temp_dir.join("extracted");
    fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;

    let zip_path = temp_dir.join("update.zip");
    let resp = http_agent()
        .get(download_url)
        .header("User-Agent", &format!("Rustyzen/{APP_VERSION}"))
        .call()
        .map_err(|e| format!("Download error: {e}"))?;

    let bytes = resp
        .into_body()
        .read_to_vec()
        .map_err(|e| format!("Read error: {e}"))?;
    fs::write(&zip_path, &bytes).map_err(|e| format!("Write zip error: {e}"))?;

    // Windows 10/11 includes tar.exe which extracts .zip cleanly without opening a console
    let mut tar_cmd = Command::new("tar.exe");
    tar_cmd
        .arg("-xf")
        .arg(&zip_path)
        .arg("-C")
        .arg(&extract_dir);
    #[cfg(windows)]
    tar_cmd.creation_flags(CREATE_NO_WINDOW);
    let tar_out = tar_cmd
        .output()
        .map_err(|e| format!("Extract error: {e}"))?;
    if !tar_out.status.success() {
        return Err(format!(
            "Extract failed: {}",
            String::from_utf8_lossy(&tar_out.stderr)
        ));
    }

    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let install_dir = current_exe
        .parent()
        .ok_or_else(|| "Unable to determine install directory".to_string())?;
    let pid = std::process::id();

    // Locate extracted rustyzen.exe (either root of zip or inside one subfolder)
    let source_dir = if extract_dir.join("rustyzen.exe").exists() {
        extract_dir.clone()
    } else {
        fs::read_dir(&extract_dir)
            .ok()
            .and_then(|mut it| {
                it.find_map(|e| {
                    let p = e.ok()?.path();
                    if p.is_dir() && p.join("rustyzen.exe").exists() {
                        Some(p)
                    } else {
                        None
                    }
                })
            })
            .ok_or_else(|| "Extracted archive does not contain rustyzen.exe".to_string())?
    };

    let bat_path = temp_dir.join("apply_update.bat");
    let script = format!(
        "@echo off\r\n\
        :waitloop\r\n\
        tasklist /FI \"PID eq {pid}\" 2>NUL | find /I \"{pid}\" >NUL\r\n\
        if not errorlevel 1 (\r\n\
            timeout /t 1 /nobreak >NUL\r\n\
            goto waitloop\r\n\
        )\r\n\
        xcopy /E /I /Y \"{src}\\*\" \"{dst}\\\" >NUL\r\n\
        start \"\" \"{exe}\"\r\n\
        rmdir /S /Q \"{tmp}\" >NUL 2>&1\r\n",
        pid = pid,
        src = source_dir.display(),
        dst = install_dir.display(),
        exe = current_exe.display(),
        tmp = temp_dir.display(),
    );
    let mut f = fs::File::create(&bat_path).map_err(|e| e.to_string())?;
    f.write_all(script.as_bytes()).map_err(|e| e.to_string())?;

    let mut cmd = Command::new("cmd.exe");
    cmd.args(["/C", &bat_path.display().to_string()]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn()
        .map_err(|e| format!("Failed to launch updater: {e}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_semver_tuple() {
        assert_eq!(parse_semver_tuple("v0.1.1"), Some((0, 1, 1)));
        assert_eq!(parse_semver_tuple("0.2.0"), Some((0, 2, 0)));
        assert!(parse_semver_tuple("v0.1.1").unwrap() < parse_semver_tuple("v0.2.0").unwrap());
    }
}
