//! # PostHogPlugin::Constants::ApiKey: the PostHog project token
//!
//! ## What this is
//!
//! PostHog project token (`Authorize` in `.env.Land.PostHog`).
//!
//! ## What it refuses
//!
//! A runtime override: the value is `env!`, baked at compile time, so a binary
//! cannot carry a token its build did not see.

pub const Const:&str = env!("Authorize");
