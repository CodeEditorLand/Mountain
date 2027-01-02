//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::Environment::IsPortableEnvironmentName: reject keys with characters outside the portable POSIX set so a hostile rc-file cannot inject shell metacharacters

/// Reject keys with characters outside the portable POSIX set so a
/// hostile rc-file can't sneak shell metacharacters into our env via a
/// crafted `Key=` line. Standard env-var names are
/// `[A-Za-z_][A-Za-z0-9_]*`; anything else is dropped silently.
pub(crate) fn Fn(Name: &str) -> bool {
	let mut Chars = Name.chars();

	match Chars.next() {
		Some(C) if C.is_ascii_alphabetic() || C == '_' => {},

		_ => return false,
	}

	Chars.all(|C| C.is_ascii_alphanumeric() || C == '_')
}

use std::time::Duration;
