//! # Protocol::Delegation::Stat::Subject: the function each realisation's policy is read from.

/// The function each realisation's policy is read from.
pub const Const:&[(&str, &str)] = &[
	("NativeIPC", "Fn"),
	("ManagedIPC", "Fn"),
	("CocoonRPC", "Fn"),
	("CommonReader", "StatFileImpl"),
];
