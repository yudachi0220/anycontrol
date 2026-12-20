pub const APP_VERSION: &str = env!("RC_APP_VERSION");

/// Custom fork builds compile with `RC_CUSTOM_BUILD` set: the updater then
/// cuts all ties to upstream (no manifest fetch, no upstream version nagging).
pub const CUSTOM_BUILD: bool = option_env!("RC_CUSTOM_BUILD").is_some();

#[cfg(any(test, win_mac_desktop))]
/// Own fork: the app's links (release notes, repo) point here, not upstream.
pub const GITHUB_URL: &str = "https://github.com/yudachi0220/remote-control";

/// Product brand shown in titles, tray, notifications and dialogs.
pub const APP_NAME: &str = "AnyControl";

#[cfg(windows)]
pub const MANIFEST: &str = "latest.json";
#[cfg(target_os = "macos")]
pub const MANIFEST: &str = "latest-macos.json";
#[cfg(target_os = "linux")]
pub const MANIFEST: &str = "latest-linux.json";

#[cfg(any(test, win_mac_desktop))]
pub fn manifest_urls() -> Vec<String> {
    manifest_urls_for(MANIFEST)
}

#[cfg(any(test, win_mac_desktop))]
pub fn manifest_urls_for(manifest: &str) -> Vec<String> {
    const CNB_REPO: &str = "yudachi0220/remote-control";
    let mut urls = Vec::with_capacity(2);
    if !CNB_REPO.is_empty() {
        urls.push(format!("https://cnb.cool/{CNB_REPO}/-/releases/download/latest/{manifest}"));
    }
    urls.push(format!("{GITHUB_URL}/releases/latest/download/{manifest}"));
    urls
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn linux_never_requests_desktop_manifests() {
    let urls = manifest_urls();
    assert!(!urls.is_empty());
    assert!(urls.iter().all(|url| url.ends_with("/latest-linux.json")));
}
