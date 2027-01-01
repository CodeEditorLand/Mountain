//! # LibraryMountain::Diagnostics::Gate::EnvTruthy: truthy environment value

/// Whether an environment variable holds a truthy value
/// (`1`/`on`/`true`/`yes`).
#[cfg(any(feature = "Debug", feature = "ResearchPreview"))]
pub fn Fn(Name:&str) -> bool {

	matches!(
		Hosted::Environment::Read::String(Name).as_deref().map(str::trim),

		Some("1") | Some("on") | Some("true") | Some("yes")
	)
}
