//! # CLI::FlagValue: how one argv flag token consumes values and paths
//!
//! ## Contract
//!
//! - `Kind(<Token>) -> Enum`: classifies a flag token by how many following
//!   argv tokens belong to it: `None` (boolean, unknown or inline `=` form),
//!   `Fixed(N)` (exactly N following tokens) or `Optional` (one following token
//!   when it is not another flag or the `Open` verb).
//! - `Name(<Token>) -> String`: the lowercased, separator-free flag name every
//!   spelling (`--Goto`, `--goto`, `--user-data-dir`, `--userDataDir`) resolves
//!   to.
//! - `PathMode(<Token>) -> Enum`: whether following values are filesystem paths
//!   the forwarded argv must absolutise (`Path`), goto specs (`Goto`), VSIX
//!   paths that look like files (`VSIX`) or left untouched (`Leave`).
//! - Matching ignores case and `-` / `_` separators, so every clap spelling
//!   (`--Goto`/`--goto`, `--user-data-dir`/`--userDataDir`,
//!   `--inspect-brk-extensions`/`--InspectBreakExtensions`) resolves to one
//!   flag.
//! - `MUST` cover every value-taking flag the `CLI::Verb` parser declares so
//!   the pre-clap argv split never extracts a flag value as a file target.
//!
//! ## Limits
//!
//! - Inline `--flag=value` tokens consume no following token; the splitter
//!   keeps them whole and clap parses the value.
//! - Not a parser: an unknown flag consumes nothing and stays with clap to
//!   refuse.
//!
//! Because: `Binary::Host::DeepLink::Parse::Split` must keep flag values with
//! the parser while still extracting positional targets, and that value
//! knowledge belongs beside the flag surface the parser declares.

/// How many following argv tokens one flag token consumes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CLIFlagValueEnum {
	/// The flag takes no value (boolean, unknown or inline `=` form).
	None,

	/// The flag consumes exactly this many following tokens as its values.
	Fixed(usize),

	/// The flag consumes one following token when it is not another flag or
	/// verb.
	Optional,
}

/// What kind of value a flag's following tokens carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CLIFlagPathEnum {
	/// Leave the value text unchanged (IDs, JSON arguments, ports, names).
	Leave,

	/// A filesystem path to absolutise when relative.
	Path,

	/// A `FILE(:LINE(:CHARACTER))` goto spec whose path part is absolutised.
	Goto,

	/// An extension spec: absolutise only a value naming a `.vsix` file.
	VSIX,
}

/// Classifies one flag token by how many following tokens it consumes.
pub fn Kind(Token: &str) -> CLIFlagValueEnum {
	if !Token.starts_with('-') || Token.contains('=') {
		return CLIFlagValueEnum::None;
	}

	match Normalize(Token).as_str() {
		"f"
		| "folder"
		| "workspace"
		| "userdatadir"
		| "extensionsdir"
		| "extensiondevelopmentpath"
		| "extensiondevelopmentkind"
		| "locale"
		| "extensiontestspath"
		| "extensionenvironment"
		| "debugid"
		| "disableextension"
		| "enableproposedapi"
		| "installextension"
		| "uninstallextension"
		| "category"
		| "profile"
		| "profiles"
		| "remote"
		| "g"
		| "goto"
		| "command"
		| "commandargument" => CLIFlagValueEnum::Fixed(1),

		"diff" | "d" => CLIFlagValueEnum::Fixed(2),

		"merge" | "m" => CLIFlagValueEnum::Fixed(4),

		"inspectextensions"
		| "inspectbreakextensions"
		| "inspectbrkextensions"
		| "inspectptyhost"
		| "inspectbrkptyhost"
		| "inspectagenthost"
		| "inspectbrkagenthost"
		| "inspectsharedprocess"
		| "inspectbrksharedprocess" => CLIFlagValueEnum::Optional,

		_ => CLIFlagValueEnum::None,
	}
}

/// Classifies what kind of value one flag's following tokens carry.
pub fn PathMode(Token: &str) -> CLIFlagPathEnum {
	if !Token.starts_with('-') {
		return CLIFlagPathEnum::Leave;
	}

	match Normalize(Token).as_str() {
		"f"
		| "folder"
		| "workspace"
		| "userdatadir"
		| "extensionsdir"
		| "extensiondevelopmentpath"
		| "extensiontestspath"
		| "diff"
		| "d"
		| "merge"
		| "m" => CLIFlagPathEnum::Path,

		"g" | "goto" => CLIFlagPathEnum::Goto,

		"installextension" => CLIFlagPathEnum::VSIX,

		_ => CLIFlagPathEnum::Leave,
	}
}

/// Lowercased, separator-free flag name every spelling of one flag resolves to.
pub fn Name(Token: &str) -> String { Normalize(Token) }

/// Lowercases a flag token and drops its leading dashes and `-`/`_` separators.
fn Normalize(Token: &str) -> String {
	let Trimmed = Token.trim_start_matches('-');

	let mut Normalized = String::with_capacity(Trimmed.len());

	for Character in Trimmed.chars() {
		if Character == '-' || Character == '_' {
			continue;
		}

		Normalized.extend(Character.to_lowercase());
	}

	Normalized
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn value_arity_matches_every_declared_flag_spelling() {
		assert_eq!(Kind("--Goto"), CLIFlagValueEnum::Fixed(1));

		assert_eq!(Kind("--goto"), CLIFlagValueEnum::Fixed(1));

		assert_eq!(Kind("-g"), CLIFlagValueEnum::Fixed(1));

		assert_eq!(Kind("--user-data-dir"), CLIFlagValueEnum::Fixed(1));

		assert_eq!(Kind("--Diff"), CLIFlagValueEnum::Fixed(2));

		assert_eq!(Kind("-d"), CLIFlagValueEnum::Fixed(2));

		assert_eq!(Kind("--Merge"), CLIFlagValueEnum::Fixed(4));

		assert_eq!(Kind("--install-extension"), CLIFlagValueEnum::Fixed(1));

		assert_eq!(Kind("--InspectExtensions"), CLIFlagValueEnum::Optional);

		assert_eq!(
			Kind("--inspect-brk-extensions"),
			CLIFlagValueEnum::Optional
		);

		assert_eq!(Kind("--Wait"), CLIFlagValueEnum::None);

		assert_eq!(Kind("--goto=spec"), CLIFlagValueEnum::None);

		assert_eq!(
			Kind("--extensionDevelopmentKind"),
			CLIFlagValueEnum::Fixed(1)
		);

		assert_eq!(Kind("--extensionEnvironment"), CLIFlagValueEnum::Fixed(1));

		assert_eq!(Kind("--debugId"), CLIFlagValueEnum::Fixed(1));

		assert_eq!(Kind("--inspect-ptyhost"), CLIFlagValueEnum::Optional);

		assert_eq!(Kind("--inspect-brk-agenthost"), CLIFlagValueEnum::Optional);

		assert_eq!(Kind("--inspect-sharedprocess"), CLIFlagValueEnum::Optional);
	}

	#[test]
	fn path_mode_separates_paths_goto_vsix_and_ids() {
		assert_eq!(PathMode("--Goto"), CLIFlagPathEnum::Goto);

		assert_eq!(PathMode("--user-data-dir"), CLIFlagPathEnum::Path);

		assert_eq!(PathMode("--Diff"), CLIFlagPathEnum::Path);

		assert_eq!(PathMode("--InstallExtension"), CLIFlagPathEnum::VSIX);

		assert_eq!(PathMode("--Command"), CLIFlagPathEnum::Leave);

		assert_eq!(PathMode("--CommandArgument"), CLIFlagPathEnum::Leave);
	}
}
