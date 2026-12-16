//! # PostHogPlugin::Constants::Trace: the span filter
//!
//! ## What this is
//!
//! Span and element filter (`Trace`), a RUST_LOG-shaped string consumed by
//! `IPC::DevLog::IsEnabled::Fn`; `all` enables every tag. Reserved for the
//! eventual `tracing-subscriber` EnvFilter and currently duplicated with
//! `IsEnabled`, which reads `Trace` at runtime.
//!
//! ## What it refuses
//!
//! A live filter: nothing reads this constant yet.

pub const Const:&str = env!("Trace");
