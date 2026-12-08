//! # Debug::TraceLog: the step-tracing macro
//!
//! ## What this is
//!
//! Provides `TraceStep!`, which logs a checkpoint at TRACE level so execution
//! flow through startup and shutdown can be followed step by step.
//!
//! ## What it refuses
//!
//! - A cost when tracing is off: the macro expands to one `dev_log!` call under
//!   the `lifecycle` channel, so a disabled TRACE level costs nothing beyond
//!   the call itself.

// TraceLog - debug tracing macro for fine-grained execution step tracking.

/// Logs a checkpoint message at TRACE level (for "every step" tracing).
///
/// This macro provides a low-intrusion way to trace execution flow through
/// the application startup and shutdown sequences. It expands to a single
/// dev_log!("lifecycle", ) call which incurs zero overhead when TRACE logging
/// is disabled.
///
/// # Example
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
