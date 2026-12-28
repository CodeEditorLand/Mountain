//! # LibraryMountain::FeatureAvailability::Select: profile snapshot selection
//!
//! ## Contract
//!
//! - `Fn()` returns the generated `ProfileSnapshot` for the running binary and
//!   the `Source` that selected it: `"environment"` when the generated
//!   `Current()` selector matched a profile from `LAND_PROFILE`/`LandProfile`/
//!   `Profile`; `"compiled-features"` when the compiled Cargo gates were
//!   matched against every generated `PROFILES` row through
//!   `Common::Domain::FeatureAvailability::SelectProfile::Fn` with the resolved
//!   `ProductFlavor` as the tie-breaking flavor hint; `"none"` when the
//!   generated manifest is empty.
//! - `Ambiguous` is true only for a compiled-features selection where more than
//!   one generated profile tied for the best match.
//!
//! ## Limits
//!
//! - Reads the runtime environment only through the generated `Current()`
//!   selector and `LandFixTier::Resolve("ProductFlavor")`; it does not read
//!   Cargo features directly (the generated `Compiled` map is the one gate
//!   reader).
//! - Selection is a snapshot: environment changes after first access do not
//!   re-select.

use Common::Domain::FeatureAvailability::SelectProfile::{self, Candidate};

use crate::Generated_FeatureCore::{self as Manifest, ProfileSnapshot};

/// The selected profile snapshot and how it was chosen.
#[derive(Clone, Copy, Debug)]
pub struct Selection {
	/// The chosen generated profile snapshot, if any.
	pub Profile:Option<&'static ProfileSnapshot>,

	/// `"environment"`, `"compiled-features"` or `"none"`.
	pub Source:&'static str,

	/// Whether multiple generated profiles tied for the compiled-features
	/// match.
	pub Ambiguous:bool,
}

/// Selects the generated profile snapshot for the running build.
pub fn Fn() -> Selection {
	if let Some(Profile) = Manifest::Current() {
		return Selection {
			Profile:Some(Profile),

			Source:"environment",

			Ambiguous:false,
		};
	}

	let Candidates:Vec<Candidate<'static>> = Manifest::PROFILES
		.iter()
		.map(|Each| {
			Candidate {
				Name:Each.Name,
				Flavor:Each.Flavor,
				CargoFeatures:Each.CargoFeatures,
			}
		})
		.collect();

	let Flavor = crate::LandFixTier::Resolve("ProductFlavor");

	let Compiled = |Name:&str| Manifest::Compiled(Name);

	match SelectProfile::Fn(&Candidates, &Compiled, Flavor.as_deref()) {
		Some(Selected) => {
			Selection {
				Profile:Manifest::PROFILES.get(Selected.Index),

				Source:"compiled-features",

				Ambiguous:Selected.Ambiguous,
			}
		},

		None => Selection { Profile:None, Source:"none", Ambiguous:false },
	}
}
