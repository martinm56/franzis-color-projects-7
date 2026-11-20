//! Static build info for Franzis Color Projects 7.

pub const BUILD_VERSION: &str  = "v4.8.26";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "f76c74c0103b";
pub const BUILD_TIMESTAMP: u64 = 1777164966;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Franzis Color Projects 7", BUILD_VERSION, BUILD_CHANNEL)
}
