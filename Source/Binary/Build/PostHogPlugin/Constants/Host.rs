//! # PostHogPlugin::Constants::Host: the PostHog ingestion host
//!
//! ## What this is
//!
//! PostHog ingestion host (`Beam`). Defaults to EU Cloud; operators override
//! per environment.
//!
//! ## What it refuses
//!
//! A guessed region: the host is whatever the build was given.

pub const Const:&str = env!("Beam");
