//! Static build info for Redgiant Vfx Spot Clone Tracker.

pub const BUILD_VERSION: &str  = "v2.3.2";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "c9995c20a1d0";
pub const BUILD_TIMESTAMP: u64 = 1714780598;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Redgiant Vfx Spot Clone Tracker", BUILD_VERSION, BUILD_CHANNEL)
}
