//! # LibraryMountain::Diagnostics::Gate::DebugEnabled: debug_log runtime gate

/// Runtime gate for `debug_log!`.
///
/// Requires the `Debug` feature and debug assertions, then accepts
/// `DebugLog=1`, a matching `Trace` tag, `RUST_LOG=debug|trace`, or an
/// unset `RUST_LOG` in a debug build.
#[cfg(feature = "Debug")]
pub fn Fn(Tag:&str) -> bool {

	if !crate::Generated_FeatureCore::Runtime::Feature::Debug
		|| !cfg!(debug_assertions)

	{
		return false;
	}

	if super::EnvTruthy::Fn(
		Common::Probe::Diagnostics::Trace::Variable_DebugLog::Const,
	) || super::TraceTagEnabled::Fn(Tag)

	{
		return true;
	}

	match Hosted::Environment::Read::String(
		Common::Probe::Diagnostics::Preview::Variable_RUST_LOG::Const,
	)
	.and_then(|Value| Value.parse::<log::LevelFilter>().ok())

	{
		Some(Level) => {
			matches!(Level, log::LevelFilter::Trace | log::LevelFilter::Debug)
		},

		None => true,
	}
}
