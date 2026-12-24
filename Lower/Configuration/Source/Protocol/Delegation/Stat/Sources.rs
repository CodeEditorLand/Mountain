//! # Protocol::Delegation::Stat::Sources: the four files, by realisation name.

/// The four files, by realisation name.
pub const Const:&[(&str, &str)] = &[
	(
		"NativeIPC",
		"Configuration/Source/IPC/WindServiceHandlers/FileSystem/Native/\
		 FileStatNative.rs",
	),
	(
		"ManagedIPC",
		"Configuration/Source/IPC/WindServiceHandlers/FileSystem/Managed/\
		 FileStat.rs",
	),
	("CocoonRPC", "Configuration/Source/RPC/CocoonService/FileSystem/Stat.rs"),
	(
		"CommonReader",
		"Configuration/Source/Environment/FileSystemProvider/ReadOperations.rs",
	),
];
