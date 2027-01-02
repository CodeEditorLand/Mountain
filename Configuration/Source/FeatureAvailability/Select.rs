//! # LibraryMountain::FeatureAvailability::Select: profile snapshot selection
//!
//! ## Contract
//!
//! - `Fn()` returns the canonical `Row<ProfileSelectionKind>` selection row for
//!   the running binary: `Body.Profile` is the generated `ProfileSnapshot`,
//!   `Body.Source` is the selector that chose it through the generated typed
//!   runtime API (`Generated_FeatureCore::Runtime::Profile::Select`):
//!   `"environment"` when the environment selector matched a profile from
//!   `LAND_PROFILE`/`LandProfile`/`Profile`; `"compiled-features"` when the
//!   compiled Cargo gates were matched against every generated `PROFILES` row
//!   through `Common::Domain::FeatureAvailability::SelectProfile::Fn` with the
//!   generated `Runtime::Flavor::Current` value (runtime `ProductFlavor`
//!   override, else the selected profile flavor) as the tie-breaking flavor
//!   hint; `"none"` when no generated profile matches.
//! - `Body.Ambiguous` is true only for a compiled-features selection where more
//!   than one generated profile tied for the best match.
//!
//! ## Limits
//!
//! - Reads the runtime environment only through the generated `Runtime`
//!   selectors (`Runtime::Flavor::Current`); it does not read Cargo features
//!   directly (the generated compile-time feature constants are the one gate
//!   reader).
//! - Selection is a snapshot: environment changes after first access do not
//!   re-select.

/// Typed body of one profile selection row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionFields {
	/// The chosen generated profile snapshot, if any.
	pub Profile: Option<&'static ProfileSnapshot>,

	/// `"environment"`, `"compiled-features"` or `"none"`.
	pub Source: &'static str,

	/// Whether multiple generated profiles tied for the compiled-features
	/// match.
	pub Ambiguous: bool,
}

/// Canonical Container subject kind for one profile selection row.
Common::Define_Notice_Kind!(
	ProfileSelectionKind,
	"FeatureAvailabilitySelection",
	SelectionFields
);

/// The selected profile snapshot and how it was chosen: canonical
/// `Container<ProfileSelectionKind>` row.
pub type Selection = Common::Notice::Row<ProfileSelectionKind>;

/// Selects the generated profile snapshot for the running build.
pub fn Fn() -> Selection {
	let Flavor = Runtime::Flavor::Current();

	match Runtime::Profile::Select(Flavor.as_deref()) {
		Some(Selected) => {
			Selection::From_Body(
				String::from("FeatureAvailabilitySelection"),
				SelectionFields {
					Profile: Some(Selected.Profile),

					Source: Selected.Source,

					Ambiguous: Selected.Ambiguous,
				},
			)
		},

		None => {
			Selection::From_Body(
				String::from("FeatureAvailabilitySelection"),
				SelectionFields {
					Profile: None,
					Source: "none",
					Ambiguous: false,
				},
			)
		},
	}
}

use crate::Generated_FeatureCore::{ProfileSnapshot, Runtime};
