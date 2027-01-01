//! # Protocol::Delegation::Stat::Sources: the two files, by realisation name.

/// The two files, by realisation name.
pub const Const:&[(&str, &str)] = &[
	(
		"NativeIPC",

		"Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/\
		 File/FileStatNative.rs",
	),

	(
		"CommonReader",

		"Configuration/Source/Environment/Workspace/FileSystemProvider/\
		 ReadOperations/StatFileImpl.rs",
	),
];
