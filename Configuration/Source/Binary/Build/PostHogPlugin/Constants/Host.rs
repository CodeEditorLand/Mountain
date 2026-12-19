//! # Mountain::Binary::Build::PostHogPlugin::Constants::Host: the PostHog ingestion host
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Beam` value; the repository `.env.Land.PostHog`
//!   sets it to EU Cloud (`https://eu.i.posthog.com`).
//! - `Initialize::Fn` passes it to the PostHog client options and
//!   `HydrateRuntimeEnvironment::Fn` copies it to the runtime `Beam` variable.
//! - Refuses a runtime override (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Does not validate or normalize the host URL.

/// PostHog ingestion host from the compile-time `Beam` environment variable.
pub const Const:&str = env!("Beam");
