//! # LibraryMountain::Diagnostics::Macro::DebugLog: debug_log! macro

/// `debug_log!`-style statement: compiled out unless `feature = "Debug"`.
#[macro_export]
macro_rules! debug_log {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(feature = "Debug")]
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
