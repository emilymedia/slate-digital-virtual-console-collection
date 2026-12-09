//! Static build info for Slate Digital Virtual Console Collection.

pub const BUILD_VERSION: &str  = "v3.6.27";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "ee6039177094";
pub const BUILD_TIMESTAMP: u64 = 1721691100;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Slate Digital Virtual Console Collection", BUILD_VERSION, BUILD_CHANNEL)
}
