//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::Approximation: typed approximation rows
//!
//! ## Contract
//!
//! - Typed record and registry of the Land-internal search approximations the
//!   workbench text search exposes on the `search:findInFiles` boundary, so
//!   each difference from stock VS Code is a named row with its limit and
//!   rationale instead of a silent implicit behavior (task-43 parity rule).
//! - `Approximations() -> &'static [Approximation]` lists every row in a stable
//!   order; `ApproximationNames()` lists their kebab-case names.
//! - `MUST` keep every approximation that changes what the renderer sees named
//!   here; adding a new limit to the provider requires a row here.
//!
//! ## Limits
//!
//! - The rows describe provider-side projection limits only; before/after
//!   context and multi-line ranges stay stock-owned semantics.
//! - Rows are static metadata: no runtime toggles, no per-build capability
//!   selection.

/// One Land-internal projection approximation of the workbench text search.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TypesApproximationRow {
	/// Kebab-case row name surfaced to gates and parity reports.
	pub(crate) name: &'static str,

	/// The value the provider enforces for this limit.
	pub(crate) limit: &'static str,

	/// Why this limit exists.
	pub(crate) reason: &'static str,
}

/// Every approximation row, in stable order.
pub(crate) const APPROXIMATIONS: [TypesApproximationRow; 3] = [
	TypesApproximationRow {
		name: "preview-byte-cap",

		limit: "512 bytes per matched line preview",

		reason: "super-long minified lines would otherwise force the renderer \
		         to lay out massive rows and grow the column map proportionally",
	},
	TypesApproximationRow {
		name: "max-columns-per-line",

		limit: "100 column ranges per matched line",

		reason: "bounds per-line work when a regex matches every character on \
		         a long minified line",
	},
	TypesApproximationRow {
		name: "utf16-column-projection",

		limit: "0-based UTF-16 code units of the serialized preview string",

		reason: "VS Code renders in UTF-16 code units; the sink pre-converts \
		         bytes to code units and the boundary only translates 1-based \
		         positions",
	},
];

/// The approximation rows, in stable order.
pub(crate) fn Approximations() -> &'static [TypesApproximationRow] {
	&APPROXIMATIONS
}

/// Kebab-case names of every approximation row, in stable order.
pub(crate) fn ApproximationNames() -> Vec<&'static str> {
	APPROXIMATIONS.iter().map(|Each| Each.name).collect()
}

#[cfg(test)]
mod Test {
	use super::{ApproximationNames, Approximations};

	/// Every row is reported and its name is unique. The row count is not the
	/// contract: the uniqueness of names is.
	#[test]
	fn rows_are_named_and_unique() {
		let Names = ApproximationNames();

		let Mut = |Each: &'static str| {
			Names.iter().filter(|Name| **Name == Each).count()
		};

		assert_eq!(Approximations().len(), Names.len());

		assert!(Names.iter().all(|Name| Mut(Name) == 1));

		assert!(Names.contains(&"preview-byte-cap"));
	}
}
