//! # LibraryMountain::FactTable::Adapters::Constant_Rows: Constants adapter rows

/// Adapter rows for the const-only `Constants` table.
pub(in crate::FactTable) const Const: &[ShapesConstant_Row] = &[
	ShapesConstant_Row {
		Name: "ManagedSettingsMacOS",

		Value: crate::Tables::Constants::ManagedSettingsMacOS,
	},
	ShapesConstant_Row {
		Name: "ManagedSettingsLinux",

		Value: crate::Tables::Constants::ManagedSettingsLinux,
	},
	ShapesConstant_Row {
		Name: "ManagedSettingsWindowsVendor",

		Value: crate::Tables::Constants::ManagedSettingsWindowsVendor,
	},
	ShapesConstant_Row {
		Name: "FolderConfigFolderName",

		Value: crate::Tables::Constants::FolderConfigFolderName,
	},
	ShapesConstant_Row {
		Name: "FolderSettingsName",

		Value: crate::Tables::Constants::FolderSettingsName,
	},
	ShapesConstant_Row {
		Name: "FolderSettingsPath",

		Value: crate::Tables::Constants::FolderSettingsPath,
	},
	ShapesConstant_Row {
		Name: "ExtensionsConfig",

		Value: crate::Tables::Constants::ExtensionsConfig,
	},
	ShapesConstant_Row {
		Name: "DisabledExtensionsStoragePath",

		Value: crate::Tables::Constants::DisabledExtensionsStoragePath,
	},
	ShapesConstant_Row {
		Name: "EnabledExtensionsStoragePath",

		Value: crate::Tables::Constants::EnabledExtensionsStoragePath,
	},
	ShapesConstant_Row {
		Name: "ManagedSettingsFileName",

		Value: crate::Tables::Constants::ManagedSettingsFileName,
	},
];

use crate::FactTable::Shapes::Constant_Row::ShapesConstant_Row;
