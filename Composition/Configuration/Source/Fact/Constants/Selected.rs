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
