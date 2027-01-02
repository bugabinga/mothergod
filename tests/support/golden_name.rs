//! The naming rules of `tests/golden/` fixtures: `v<FORMAT_VERSION>-<name>`,
//! with the level as the second segment where it is not the default:
//! `v<FORMAT_VERSION>-extreme-<name>` is a frame of
//! [`mothergod::Level::Extreme`], `v<FORMAT_VERSION>-fast-<name>` one of
//! [`mothergod::Level::Fast`].
//!
//! `tests/golden.rs` reads a fixture by them and `bench`'s `bump_fixtures`
//! re-records a pair by them, so the rules have one home (issue #1914).

/// The version a fixture's name declares, `None` when it has none.
pub fn declared_version(name: &str) -> Option<u8> {
    name.strip_prefix('v')
        .and_then(|rest| rest.split('-').next())
        .and_then(|v| v.parse().ok())
}

/// The level a fixture's frame was written at, from the name segment after
/// its version: `extreme` is [`mothergod::Level::Extreme`], `fast` is
/// [`mothergod::Level::Fast`], anything else the default.
pub fn level_of(name: &str) -> mothergod::Level {
    match name.split('-').nth(1) {
        Some("extreme") => mothergod::Level::Extreme,
        Some("fast") => mothergod::Level::Fast,
        _ => mothergod::Level::default(),
    }
}
