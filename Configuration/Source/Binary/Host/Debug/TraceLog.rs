//! # LibraryMountain::Binary::Host::Debug::TraceLog: the step-tracing macro
//!
//! ## Contract
//!
//! - `TraceStep!(<Format>, <Args...>)`: expands to one `dev_log!("lifecycle",
//!   ...)` call, so checkpoints are emitted on the `lifecycle` tag only when
//!   the build is debug and `Trace` enables that tag.
//! - Refuses release output: `dev_log!` gates on `cfg!(debug_assertions)` and
//!   compiles out in release builds (mechanism: macro `cfg!` check).
//!
//! ## Limits
//!
//! - Does not use a tracing subscriber or a `TRACE` log level; output is
//!   controlled by the runtime `Trace` tag filter.
//! - Only a thin wrapper around `dev_log!`; it adds no prefix or timestamp.

/// Logs a checkpoint on the `lifecycle` dev-log tag.
///
/// Expands to a single `dev_log!("lifecycle", ...)` call; in release builds
/// the macro body is compiled out by `dev_log!`.
///
/// # Examples
///
/// ```rust,ignore
/// TraceStep!("[Boot] [Runtime] Building Tokio runtime...");
/// TraceStep!("[Boot] [Setup] Configuration loaded: {}", ConfigPath);
/// ```
#[macro_export]
macro_rules! TraceStep {

	($($arg:tt)*) => {{
		dev_log!("lifecycle", $($arg)*);
	}};
}
