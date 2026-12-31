//! # MountainComposition::Fact::Constants::Selected: The selected upstream symbol and the Rust const name it is emitted as.

/// The selected upstream symbol and the Rust const name it is emitted as.
pub(crate) const Const:&[(&str, &str)] = &[
	("MANAGED_SETTINGS_MACOS_FILE_PATH", "ManagedSettingsMacOS"),
	("MANAGED_SETTINGS_LINUX_FILE_PATH", "ManagedSettingsLinux"),
	("MANAGED_SETTINGS_WINDOWS_DIR", "ManagedSettingsWindowsVendor"),
	("FOLDER_CONFIG_FOLDER_NAME", "FolderConfigFolderName"),
	("FOLDER_SETTINGS_NAME", "FolderSettingsName"),
	("FOLDER_SETTINGS_PATH", "FolderSettingsPath"),
	("EXTENSIONS_CONFIG", "ExtensionsConfig"),
	("DISABLED_EXTENSIONS_STORAGE_PATH", "DisabledExtensionsStoragePath"),
	("ENABLED_EXTENSIONS_STORAGE_PATH", "EnabledExtensionsStoragePath"),
];

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as Selected;
use crate::{
	Fact::Constants::{
		EmitConstants::Fn as EmitConstants,
		Facts::Const as Facts,
		File::Const as File,
		Find::Fn as Find,
		Fn::Fn,
		ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst,
		ManagedSettingsPathSymbol::Const as ManagedSettingsPathSymbol,
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};
