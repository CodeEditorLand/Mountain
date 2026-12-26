//! # LibraryMountain::FactTable::Adapters::Constant_Rows: Constants adapter rows

/// Adapter rows for the const-only `Constants` table.
pub(in crate::FactTable) const Const:&[Struct] = &[
	Struct {

		Name:"ManagedSettingsMacOS",

		Value:crate::Tables::Constants::ManagedSettingsMacOS,
	},

	Struct {

		Name:"ManagedSettingsLinux",

		Value:crate::Tables::Constants::ManagedSettingsLinux,
	},

	Struct {

		Name:"ManagedSettingsWindowsVendor",

		Value:crate::Tables::Constants::ManagedSettingsWindowsVendor,
	},

	Struct {

		Name:"FolderConfigFolderName",

		Value:crate::Tables::Constants::FolderConfigFolderName,
	},

	Struct {

		Name:"FolderSettingsName",

		Value:crate::Tables::Constants::FolderSettingsName,
	},

	Struct {

		Name:"FolderSettingsPath",

		Value:crate::Tables::Constants::FolderSettingsPath,
	},

	Struct {

		Name:"ExtensionsConfig",

		Value:crate::Tables::Constants::ExtensionsConfig,
	},

	Struct {

		Name:"DisabledExtensionsStoragePath",

		Value:crate::Tables::Constants::DisabledExtensionsStoragePath,
	},

	Struct {

		Name:"EnabledExtensionsStoragePath",

		Value:crate::Tables::Constants::EnabledExtensionsStoragePath,
	},

	Struct {

		Name:"ManagedSettingsFileName",

		Value:crate::Tables::Constants::ManagedSettingsFileName,
	},
];

use crate::FactTable::Shapes::Constant_Row::Struct;
