//! # LibraryMountain::Diagnostics::Macro::DebugLog: debug_log! macro

/// `debug_log!`-style statement: compiled out unless `feature = "Debug"` and
/// `debug_assertions` are both on (the runtime gate refuses release builds, so
/// gating the expansion too strips the format string and call before codegen).
#[macro_export]
macro_rules! debug_log {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(all(feature = "Debug", debug_assertions))]
		{
			if $crate::Diagnostics::Gate::DebugEnabled::Fn($Tag) {
				$crate::Diagnostics::Write::DebugWrite::Fn(
					$Tag,

					&format!($($Argument)*),
				);
			}
		}
	}};
}
