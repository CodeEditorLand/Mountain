//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm::MatchInstalled: alias to installed version
//!
//! ## Contract
//!
//! - `Fn(Alias, Installed) -> Option<String>`: resolves an alias value to an
//!   installed version directory name. Accepts an exact directory name or a
//!   numeric prefix (`20`, `v20.11`) and picks the highest matching version
//!   (mechanism: `CompareVersions::Fn`).
//! - Refuses an empty, non-numeric or non-matching alias with `None`
//!   (mechanism: `Option`, `is_ascii_digit` and `filter`).
//!
//! ## Limits
//!
//! - Does not resolve named aliases or ranges such as `lts/*`; `DefaultAlias::Fn`
//!   reads alias files first.

/// Resolves an alias value to an installed version directory name.
///
/// Accepts an exact directory name or a numeric prefix (`20`, `v20.11`) and
/// picks the highest matching version.
pub(super) fn Fn(Alias:&str, Installed:&[String]) -> Option<String> {

	let Trimmed = Alias.trim();

	if Trimmed.is_empty() {
		return None;
	}

	if let Some(Exact) = Installed.iter().find(|Name| Name.as_str() == Trimmed)

	{
		return Some(Exact.clone());
	}

	let Normalized = Trimmed.trim_start_matches('v');

	if !Normalized.chars().next()?.is_ascii_digit() {
		return None;
	}

	let Prefix = format!("{}.", Normalized);

	Installed
		.iter()
		.filter(|Name| {
			let Candidate = Name.trim_start_matches('v');

			Candidate == Normalized || Candidate.starts_with(&Prefix)
		})
		.max_by(|A, B| CompareVersions::Fn(A.as_str(), B.as_str()))
		.cloned()
}

/// Proves exact and prefix aliases pick the right installed version.
#[cfg(test)]
mod Tests {
	use super::Fn;

	/// Asserts exact and prefix aliases pick the right installed version.
	#[test]
	fn AliasMatchesExactOrHighestPrefixVersion() {
		let Installed:Vec<String> =
			vec!["v18.19.0", "v20.9.0", "v20.11.0", "v22.1.0"]
				.into_iter()
				.map(str::to_string)
				.collect();

		assert_eq!(
			Fn("v20.9.0", &Installed),

			Some("v20.9.0".to_string())
		);

		assert_eq!(
			Fn("20", &Installed),

			Some("v20.11.0".to_string())
		);

		assert_eq!(
			Fn("v20.11", &Installed),

			Some("v20.11.0".to_string())
		);

		assert_eq!(
			Fn("18", &Installed),

			Some("v18.19.0".to_string())
		);

		assert_eq!(Fn("lts/*", &Installed), None);

		assert_eq!(Fn("", &Installed), None);
	}
}

use super::CompareVersions;
