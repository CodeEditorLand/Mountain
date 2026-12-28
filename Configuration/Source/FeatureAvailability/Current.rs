//! # LibraryMountain::FeatureAvailability::Current: the process-wide report
//!
//! ## Contract
//!
//! - `Fn() -> &'static Report`: lazily selects the generated profile snapshot
//!   (`Select::Fn()`), builds the report (`Report::Build` or `Report::Missing`)
//!   once per process and returns the same immutable report afterwards.
//! - On first build every returned `Fallback::Notice` is recorded through
//!   `Fallback::Record`, which emits the structured OTel fallback counter/span
//!   and fills the bounded ledger exactly once.
//!
//! ## Limits
//!
//! - Immutable for the process lifetime; a runtime environment change does not
//!   re-select the profile.

use std::sync::LazyLock;

use super::{Fallback, Select};

/// Returns the process-wide runtime availability report for this build.
pub fn Fn() -> &'static super::Report::Report {

	static CURRENT:LazyLock<super::Report::Report> = LazyLock::new(|| {
		let Selection = Select::Fn();

		match Selection.Profile {
			Some(Profile) => {
				let Report = super::Report::Build(
					Profile,

					Selection.Source,

					Selection.Ambiguous,
				);

				for Notice in &Report.Fallbacks {
					Fallback::Record(Notice);
				}

				Report
			},

			None => super::Report::Missing(),
		}
	});

	&CURRENT
}
