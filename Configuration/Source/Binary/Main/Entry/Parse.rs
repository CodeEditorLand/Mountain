//! # LibraryMountain::Binary::Main::Entry::Parse: boot prelude, CLI and route parsing
//!
//! ## Contract
//!
//! - `Run::Fn() -> Option<Outcome::ParseOutcomeRowType>`: runs the pre-runtime boot prelude,
//!   builds the Tokio runtime, splits argv into clap arguments and deep-link
//!   targets, queues the targets for readiness-gated delivery, parses the CLI
//!   verb and resolves the `Route` record.
//! - `MUST` install the panic hook before building the Tokio runtime.
//! - `MUST` hand the filtered `CLIArgs` (program name included) to clap and
//!   never the raw argv.
//! - Refuses a runtime build failure by logging and returning `None`.
//!
//! ## Limits
//!
//! - Does not build state, the Tauri app or the event loop.
//! - Does not deliver deep-link targets itself.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The boot values parsed before state and window construction.
pub mod Outcome;

/// Runs the pre-runtime prelude, builds the runtime and parses CLI and route.
pub mod Run;
