//! # LibraryMountain::Binary::Main::AppLifecycle::TraceStep: lifecycle checkpoint macro
//!
//! ## Contract
//!
//! - TraceStep!(...): logs a lifecycle checkpoint through dev_log!. 
//!
//! ## Limits
//!
//! - Macro only; no behaviour beyond the log line.

/// Logs a lifecycle checkpoint through `dev_log!`.
macro_rules! TraceStep {

	($($arg:tt)*) => {{

		dev_log!("lifecycle", $($arg)*);
	}};
}


