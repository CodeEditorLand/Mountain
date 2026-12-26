//! # Protocol::Delegation::Stat::Sources: the four files, by realisation name.

/// The four files, by realisation name.
pub const Const:&[(&str, &str)] = &[
	(
		"NativeIPC",

		"Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/\
		 File/FileStatNative.rs",
	),

	(
		"ManagedIPC",

		"Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Managed/\
		 Read/FileStat.rs",
	),

	(
		"CocoonRPC",

		"Configuration/Source/RPC/Cocoon/CocoonService/Handler/Legacy/\
		 FileSystem/Stat.rs",
	),

	(
		"CommonReader",

		"Configuration/Source/Environment/Workspace/FileSystemProvider/\
		 ReadOperations/StatFileImpl.rs",
	),
];
