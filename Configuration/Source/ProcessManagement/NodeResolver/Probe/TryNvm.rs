//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm: nvm Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: tries the `Nvm` row of
//!   `Common::Probe::ToolInstall` (`NVM_BIN/<node>`), then walks the
//!   `NvmVersions` row (`$NVM_DIR` or `$HOME/.nvm`, then `versions/node`) and
//!   resolves nvm's `alias/default` chain (`default` -> another alias such as
//!   `lts-iron` -> a version or version prefix) against the installed
//!   `<version>` directories. When the alias is missing or unresolvable it
//!   picks the highest installed version by numeric `major.minor.patch`
//!   ordering (lexicographic tie-break), returning `NodeSource::Nvm`.
//! - `MUST` read its install roots from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism: `ToolInstall::Query::FirstDir::Fn` on
//!   `ToolInstall::Environment::Nvm::Const` and
//!   `ToolInstall::Environment::NvmVersions::Const`).
//! - Refuses missing `NVM_BIN`/`NVM_DIR`/`HOME` or no installed version by
//!   returning `None` (mechanism: `Option`/`?` and `read_dir`).
//!
//! ## Limits
//!
//! - Reads alias files only from `<NVM_DIR>/alias/`; nvm-windows'
//!   `settings.txt` `path` override is not consulted.
//! - An alias chain longer than eight hops is treated as unresolvable and falls
//!   back to the highest installed version.
//! - Prerelease or non-numeric version directory names rank below numeric parts
//!   and are ordered lexicographically.

/// Returns nvm's active Node binary, the installed version selected by
/// `alias/default`, or the highest installed version.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	if let Some(ActiveBin) =
		ToolInstall::Query::FirstDir::Fn(ToolInstall::Environment::Nvm::Const)

	{
		let Candidate = ActiveBin.join(NodeExecutableName::Fn());

		if Candidate.exists() {
			return Some(ResolvedNode::Struct {
				Path:Candidate,
				Source:NodeSource::Enum::Nvm,
			});
		}
	}

	let VersionsDirectory = ToolInstall::Query::FirstDir::Fn(
		ToolInstall::Environment::NvmVersions::Const,
	)?;

	let Entries = std::fs::read_dir(&VersionsDirectory).ok()?;

	let mut Installed:Vec<(String, PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let NodePath = Entry.path().join("bin").join(NodeExecutableName::Fn());

		if !NodePath.exists() {
			continue;
		}

		Installed
			.push((Entry.file_name().to_string_lossy().into_owned(), NodePath));
	}

	if Installed.is_empty() {
		return None;
	}

	let Names:Vec<String> =
		Installed.iter().map(|(Name, _)| Name.clone()).collect();

	// `VersionsDirectory` is `<NVM_DIR>/versions/node`, so the alias files
	// live two parents up in `<NVM_DIR>/alias/`.
	let SelectedByAlias = VersionsDirectory
		.parent()
		.and_then(|Versions| Versions.parent())
		.and_then(|NvmDirectory| DefaultAlias(NvmDirectory, &Names))
		.and_then(|Name| Installed.iter().position(|(Entry, _)| *Entry == Name))
		.and_then(|Index| Installed.get(Index).cloned());

	(match SelectedByAlias {
		Some(Found) => Some(Found),

		None => {
			Installed.into_iter().max_by(|A, B| CompareVersions(&A.0, &B.0))
		},
	})
	.map(|(_, Path)| {
		ResolvedNode::Struct { Path, Source:NodeSource::Enum::Nvm }
	})
}

/// Reads one nvm alias file and returns its trimmed target.
///
/// Refuses empty names, backslashes, `..` segments and absolute paths so an
/// alias value cannot read outside `<NVM_DIR>/alias/`.
fn ReadAlias(NvmDirectory:&Path, Name:&str) -> Option<String> {

	let Trimmed = Name.trim();

	if Trimmed.is_empty()

		|| Trimmed.starts_with('/')

		|| Trimmed.contains('\\')

		|| Trimmed.contains("..")

	{
		return None;
	}

	let Raw = std::fs::read_to_string(NvmDirectory.join("alias").join(Trimmed))
		.ok()?;

	let Target = Raw.trim();

	if Target.is_empty() { None } else { Some(Target.to_string()) }
}

/// Follows nvm's `alias/default` chain and resolves the final target against
/// the installed version directory names.
fn DefaultAlias(NvmDirectory:&Path, Installed:&[String]) -> Option<String> {

	let mut Current = ReadAlias(NvmDirectory, "default")?;

	for _ in 0..8 {
		if let Some(Matched) = MatchInstalled(Current.as_str(), Installed) {
			return Some(Matched);
		}

		let Next = ReadAlias(NvmDirectory, &Current)?;

		if Next == Current {
			return None;
		}

		Current = Next;
	}

	None
}

/// Resolves an alias value to an installed version directory name.
///
/// Accepts an exact directory name or a numeric prefix (`20`, `v20.11`) and
/// picks the highest matching version.
fn MatchInstalled(Alias:&str, Installed:&[String]) -> Option<String> {

	let Trimmed = Alias.trim();

	if Trimmed.is_empty() {
		return None;
	}

	if let Some(Exact) = Installed.iter().find(|Name| Name.as_str() == Trimmed)

	{
		return Some(Exact.clone());
	}

	let Normalized = Trimmed.trim_start_matches('v');

	if !Normalized.chars().next()?.is_ascii_digit() {
		return None;
	}

	let Prefix = format!("{}.", Normalized);

	Installed
		.iter()
		.filter(|Name| {
			let Candidate = Name.trim_start_matches('v');

			Candidate == Normalized || Candidate.starts_with(&Prefix)
		})
		.max_by(|A, B| CompareVersions(A.as_str(), B.as_str()))
		.cloned()
}

/// Numeric `major.minor.patch` components of a version directory name.
fn VersionParts(Version:&str) -> Vec<u64> {

	Version
		.trim()
		.trim_start_matches('v')
		.split('.')
		.map(|Part| {
			{
				let Eliminated:String = Part
					.chars()
					.take_while(|Character| Character.is_ascii_digit())
					.collect();

				Eliminated
			}
			.parse::<u64>()
			.unwrap_or(0)
		})
		.collect()
}

/// Compares two version directory names numerically, then lexicographically.
fn CompareVersions(A:&str, B:&str) -> std::cmp::Ordering {

	let PartsA = VersionParts(A);

	let PartsB = VersionParts(B);

	let Count = PartsA.len().max(PartsB.len());

	for Index in 0..Count {
		let Left = PartsA.get(Index).copied().unwrap_or(0);

		let Right = PartsB.get(Index).copied().unwrap_or(0);

		if Left != Right {
			return Left.cmp(&Right);
		}
	}

	A.cmp(B)
}

use std::path::{Path, PathBuf};

use Common::Probe::ToolInstall;

use crate::ProcessManagement::NodeResolver::Contract::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Proves alias resolution and numeric version ordering without touching the
/// process environment.
#[cfg(test)]
mod Tests {
	use std::{
		cmp::Ordering,
		path::{Path, PathBuf},
	};

	use super::{CompareVersions, DefaultAlias, MatchInstalled};

	fn TempNvmDirectory(Tag:&str) -> PathBuf {
		let Unique = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Duration| Duration.as_nanos())
			.unwrap_or(0);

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

	/// Asserts numeric ordering beats lexicographic ordering.
	#[test]
	fn NumericVersionsOrderSemanticallyNotLexicographically() {
		assert_eq!(CompareVersions("v20.10.0", "v20.9.0"), Ordering::Greater);

		assert_eq!(CompareVersions("v9.0.0", "v20.0.0"), Ordering::Less);

		assert_eq!(CompareVersions("v20.11.0", "v20.11.0"), Ordering::Equal);

		assert_eq!(CompareVersions("20.11.1", "v20.11.0"), Ordering::Greater);
	}

	/// Asserts exact and prefix aliases pick the right installed version.
	#[test]
	fn AliasMatchesExactOrHighestPrefixVersion() {
		let Installed:Vec<String> =
			vec!["v18.19.0", "v20.9.0", "v20.11.0", "v22.1.0"]
				.into_iter()
				.map(str::to_string)
				.collect();

		assert_eq!(
			MatchInstalled("v20.9.0", &Installed),

			Some("v20.9.0".to_string())
		);

		assert_eq!(
			MatchInstalled("20", &Installed),

			Some("v20.11.0".to_string())
		);

		assert_eq!(
			MatchInstalled("v20.11", &Installed),

			Some("v20.11.0".to_string())
		);

		assert_eq!(
			MatchInstalled("18", &Installed),

			Some("v18.19.0".to_string())
		);

		assert_eq!(MatchInstalled("lts/*", &Installed), None);

		assert_eq!(MatchInstalled("", &Installed), None);
	}

	/// Asserts `alias/default` resolves direct versions, follows named alias
	/// chains and rejects path-escaping targets.
	#[test]
	fn DefaultAliasResolvesVersionAndFollowsAliasChain() {
		let Root = TempNvmDirectory("default");

		let Installed:Vec<String> =
			vec!["v18.19.0".to_string(), "v20.11.0".to_string()];

		assert_eq!(DefaultAlias(&Root, &Installed), None);

		WriteAlias(&Root, "default", "v18.19.0\n");

		assert_eq!(
			DefaultAlias(&Root, &Installed),

			Some("v18.19.0".to_string())
		);

		WriteAlias(&Root, "default", "lts-iron");

		WriteAlias(&Root, "lts-iron", "v20.11.0");

		assert_eq!(
			DefaultAlias(&Root, &Installed),

			Some("v20.11.0".to_string())
		);

		WriteAlias(&Root, "default", "../escape");

		assert_eq!(DefaultAlias(&Root, &Installed), None);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
