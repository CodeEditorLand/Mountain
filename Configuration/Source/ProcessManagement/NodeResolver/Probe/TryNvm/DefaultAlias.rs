//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm::DefaultAlias: nvm default alias chain
//!
//! ## Contract
//!
//! - `Fn(NvmDirectory, Installed) -> Option<String>`: reads `alias/default`,
//!   follows up to eight alias hops (`default` -> named alias -> version or
//!   version prefix) and returns the installed version directory name selected
//!   by the first resolvable target.
//! - Refuses a missing or unreadable `alias/default`, a self-referential alias,
//!   a target that never resolves within eight hops and a path-escaping target
//!   with `None` (mechanism: `Option`/`?`, `Next == Current`, the hop bound and
//!   `ReadAlias::Fn`).
//!
//! ## Limits
//!
//! - An alias chain longer than eight hops is treated as unresolvable.
//! - Does not fall back to the highest installed version; `Fn::Fn` owns that
//!   fallback.

/// Follows nvm's `alias/default` chain and resolves the final target against
/// the installed version directory names.
pub(super) fn Fn(NvmDirectory:&Path, Installed:&[String]) -> Option<String> {

	let mut Current = ReadAlias::Fn(NvmDirectory, "default")?;

	for _ in 0..8 {
		if let Some(Matched) = MatchInstalled::Fn(Current.as_str(), Installed) {
			return Some(Matched);
		}

		let Next = ReadAlias::Fn(NvmDirectory, &Current)?;

		if Next == Current {
			return None;
		}

		Current = Next;
	}

	None
}

/// Proves `alias/default` resolves direct versions, follows named alias chains
/// and rejects path-escaping targets.
#[cfg(test)]
mod Tests {
	use std::path::{Path, PathBuf};

	use super::Fn;

	fn TempNvmDirectory(Tag:&str) -> PathBuf {
		let Unique = Hosted::Time::Now_Nanos::Fn();

		let Directory = std::env::temp_dir().join(format!(
			"mountain-trynvm-{}-{}-{}",

			std::process::id(),

			Tag,

			Unique
		));

		let _ = std::fs::remove_dir_all(&Directory);

		std::fs::create_dir_all(Directory.join("alias")).expect("alias dir");

		Directory
	}

	fn WriteAlias(NvmDirectory:&Path, Name:&str, Value:&str) {
		std::fs::write(NvmDirectory.join("alias").join(Name), Value)
			.expect("alias write");
	}

	/// Asserts `alias/default` resolves direct versions, follows named alias
	/// chains and rejects path-escaping targets.
	#[test]
	fn DefaultAliasResolvesVersionAndFollowsAliasChain() {
		let Root = TempNvmDirectory("default");

		let Installed:Vec<String> =
			vec!["v18.19.0".to_string(), "v20.11.0".to_string()];

		assert_eq!(Fn(&Root, &Installed), None);

		WriteAlias(&Root, "default", "v18.19.0\n");

		assert_eq!(
			Fn(&Root, &Installed),

			Some("v18.19.0".to_string())
		);

		WriteAlias(&Root, "default", "lts-iron");

		WriteAlias(&Root, "lts-iron", "v20.11.0");

		assert_eq!(
			Fn(&Root, &Installed),

			Some("v20.11.0".to_string())
		);

		WriteAlias(&Root, "default", "../escape");

		assert_eq!(Fn(&Root, &Installed), None);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;

use super::{MatchInstalled, ReadAlias};
