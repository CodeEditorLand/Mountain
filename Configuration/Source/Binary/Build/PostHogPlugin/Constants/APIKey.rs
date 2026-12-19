//! # Mountain::Binary::Build::PostHogPlugin::Constants::APIKey: the PostHog project token
//!
//! ## Contract
//!
//! - `Const`: the PostHog project token read from the compile-time `Authorize`
//!   variable.
//! - Refuses a runtime override: the value is fixed by `env!` at compile time
//!   (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Does not validate the token or check that it is non-empty.
//! - No runtime fallback; the build environment must define `Authorize`.

/// PostHog project token from the compile-time `Authorize` environment
/// variable.
pub const Const:&str = env!("Authorize");
