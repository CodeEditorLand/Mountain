//! # LibraryMountain::Diagnostics::Gate::ResearchPreviewEnabled: ResearchPreview runtime gate

/// Runtime gate for `ResearchPreview!`.
///
/// Requires the `ResearchPreview` feature (implied by `DebugREPL`) and one
/// of `ResearchPreview=1`, `DebugREPL=1`, or a `research`/`research-preview`
/// `Trace` tag.
#[cfg(feature = "ResearchPreview")]
pub fn Fn() -> bool {

	if !crate::Generated_FeatureCore::Runtime::Feature::ResearchPreview {
		return false;
	}

	super::EnvTruthy::Fn(
		Common::Probe::Diagnostics::Preview::Variable_ResearchPreview::Const,
	) || super::EnvTruthy::Fn("DebugREPL")

		|| super::TraceTagEnabled::Fn("research-preview")

		|| super::TraceTagEnabled::Fn("research")
}
