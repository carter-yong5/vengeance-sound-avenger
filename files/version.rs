//! Static build info for Vengeance Sound Avenger.

pub const BUILD_VERSION: &str  = "v4.5.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6fb958bdb4ff";
pub const BUILD_TIMESTAMP: u64 = 1741418997;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vengeance Sound Avenger", BUILD_VERSION, BUILD_CHANNEL)
}
