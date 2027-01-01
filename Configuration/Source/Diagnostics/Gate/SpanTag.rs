//! # LibraryMountain::Diagnostics::Gate::SpanTag: span name tag

/// Leading tag of a span name: `mountain:tile:dispatch` -> `tile`,
/// `lifecycle:config:initialize` -> `lifecycle`.
#[cfg(feature = "Telemetry")]
pub(super) fn Fn(Name:&str) -> &str {

	let Rest = Name.strip_prefix("mountain:").unwrap_or(Name);

	Rest.split([':', '.']).next().unwrap_or(Rest)
}
