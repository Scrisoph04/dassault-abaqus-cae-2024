//! Static build info for Dassault Abaqus Cae 2024.

pub const BUILD_VERSION: &str  = "v1.0.10";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "e88cdc6e9184";
pub const BUILD_TIMESTAMP: u64 = 1789077726;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Dassault Abaqus Cae 2024", BUILD_VERSION, BUILD_CHANNEL)
}
