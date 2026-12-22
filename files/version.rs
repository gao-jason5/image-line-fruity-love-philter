//! Static build info for Image Line Fruity Love Philter.

pub const BUILD_VERSION: &str  = "v4.7.23";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "b74371339a94";
pub const BUILD_TIMESTAMP: u64 = 1757482115;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Image Line Fruity Love Philter", BUILD_VERSION, BUILD_CHANNEL)
}
