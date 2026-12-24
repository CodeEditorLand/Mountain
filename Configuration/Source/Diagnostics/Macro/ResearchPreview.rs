//! # LibraryMountain::Diagnostics::Macro::ResearchPreview: ResearchPreview! macro

/// Research-preview statement: compiled out unless
/// `feature = "ResearchPreview"` (implied by `DebugREPL`).
#[macro_export]
macro_rules! ResearchPreview {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(feature = "ResearchPreview")]
		{
			if $crate::Diagnostics::Gate::ResearchPreviewEnabled::Fn() {
				$crate::Diagnostics::Write::ResearchPreviewWrite::Fn(
					$Tag,

					&format!($($Argument)*),
				);
			}
		}
	}};
}
