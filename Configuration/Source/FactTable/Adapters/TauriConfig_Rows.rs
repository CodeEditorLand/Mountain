//! # LibraryMountain::FactTable::Adapters::TauriConfig_Rows: TauriConfig adapter rows

/// Adapter rows for the const-only `TauriConfig` table.
pub(in crate::FactTable) const Const:&[Struct] = &[
	Struct {
		Name:"Identifier",

		Value:crate::Tables::TauriConfig::Identifier,
	},
	Struct {
		Name:"ProductName",

		Value:crate::Tables::TauriConfig::ProductName,
	},
	Struct { Name:"Version", Value:crate::Tables::TauriConfig::Version },
	Struct {
		Name:"ExternalBinNode",

		Value:crate::Tables::TauriConfig::ExternalBinNode,
	},
];

use crate::FactTable::Shapes::Constant_Row::Struct;
