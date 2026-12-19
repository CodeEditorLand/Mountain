//! # Mountain::Binary::Build::PostHogPlugin::Client: PostHog client slot
//!
//! ## Contract
//!
//! - `Instance`: `OnceLock` holding the global PostHog client; the first
//!   `set` wins and `get` returns `None` until then.
//! - Refuses a second initialization (mechanism: `OnceLock::set` returns
//!   `Err`, which `Initialize::Fn` ignores).
//!
//! ## Limits
//!
//! - No reset or teardown; the slot lives for the process lifetime.
//! - Only `CaptureEvent::Fn` reads the slot; other emitters delegate to it.

use std::sync::OnceLock;

/// Global PostHog client slot, populated once by `Initialize::Fn`.
pub(crate) static Instance:OnceLock<posthog_rs::Client> = OnceLock::new();
