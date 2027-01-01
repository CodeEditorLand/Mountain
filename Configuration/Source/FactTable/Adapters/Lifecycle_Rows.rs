//! # LibraryMountain::FactTable::Adapters::Lifecycle_Rows: Lifecycle adapter rows

/// Adapter rows for the const-only `Lifecycle` table.
pub(in crate::FactTable) const Const: &[ShapesLifecycle_Row] = &[
	ShapesLifecycle_Row {
		Name: "Starting",

		Phase: crate::Tables::Lifecycle::Starting,
	},
	ShapesLifecycle_Row {
		Name: "Ready",

		Phase: crate::Tables::Lifecycle::Ready,
	},
	ShapesLifecycle_Row {
		Name: "Restored",

		Phase: crate::Tables::Lifecycle::Restored,
	},
	ShapesLifecycle_Row {
		Name: "Eventually",

		Phase: crate::Tables::Lifecycle::Eventually,
	},
];

use crate::FactTable::Shapes::Lifecycle_Row::ShapesLifecycle_Row;
