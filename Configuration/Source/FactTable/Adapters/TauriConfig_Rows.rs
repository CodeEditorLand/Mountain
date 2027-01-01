//! # LibraryMountain::FactTable::Adapters::TauriConfig_Rows: TauriConfig adapter rows

/// Adapter rows for the const-only `TauriConfig` table.
pub(in crate::FactTable) const Const: &[ShapesConstant_Row] = &[
	ShapesConstant_Row {
		Name: "Identifier",

		Value: crate::Tables::TauriConfig::Identifier,
	},
	ShapesConstant_Row {
		Name: "ProductName",

		Value: crate::Tables::TauriConfig::ProductName,
	},
	ShapesConstant_Row {
		Name: "Version",

		Value: crate::Tables::TauriConfig::Version,
	},
	ShapesConstant_Row {
		Name: "ExternalBinNode",

		Value: crate::Tables::TauriConfig::ExternalBinNode,
	},
];

use crate::FactTable::Shapes::Constant_Row::ShapesConstant_Row;
