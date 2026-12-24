//! # LibraryMountain::FactTable::Adapters::Lifecycle_Rows: Lifecycle adapter rows

/// Adapter rows for the const-only `Lifecycle` table.
pub(in crate::FactTable) const Const:&[Struct] = &[
	Struct { Name:"Starting", Phase:crate::Tables::Lifecycle::Starting },
	Struct { Name:"Ready", Phase:crate::Tables::Lifecycle::Ready },
	Struct { Name:"Restored", Phase:crate::Tables::Lifecycle::Restored },
	Struct {
		Name:"Eventually",

		Phase:crate::Tables::Lifecycle::Eventually,
	},
];

use crate::FactTable::Shapes::Lifecycle_Row::Struct;
