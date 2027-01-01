//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::MaxRetainedConsoleLines: console buffer bound
//!
//! ## Contract
//!
//! - `Value`: maximum number of console lines retained per debug session. The
//!   legacy `DebugConsoles` map and the `ReactorDebug` session reactor both
//!   evict the oldest lines beyond this bound after every append, so a long
//!   running adapter that streams output cannot grow the buffer without bound.
//!
//! ## Limits
//!
//! - The bound counts lines, not bytes; one very long line is retained whole.
//! - Eviction is FIFO by line; the newest line is always retained.

/// Maximum number of debug console lines retained per session.
pub const Value: usize = 10_000;
