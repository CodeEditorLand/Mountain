//! # Mountain::Binary::Build::PostHogPlugin::Client: PostHog client slot
//!
//! ## What this is
//!
//! Module-private `OnceLock` holding the PostHog ingestion client, populated
//! once by `Initialize::Fn` and read by every `Capture*::Fn`.
//!
//! ## What it refuses
//!
//! - A second initialization: the `OnceLock` ignores it; unset reads return
//!   `None`.

use std::sync::OnceLock;

pub(crate) static Instance:OnceLock<posthog_rs::Client> = OnceLock::new();
