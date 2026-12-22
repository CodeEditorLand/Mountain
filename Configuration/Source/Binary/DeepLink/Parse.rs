//! # LibraryMountain::Binary::DeepLink::Parse: argv split and target parsing
//!
//! ## Contract
//!
//! - `Target`: either `Path(PathBuf)` (a file, directory or workspace file) or
//!   `Uri(String)` (any `scheme://...` token, including `file://`).
//! - `Fn(<Argv>) -> Outcome`: walks the full argv (`Argv[0]` is the program
//!   name). It keeps the program name, the `Open` verb, every flag and the
//!   values of `--Folder` / `-F` / `--Workspace` in `CliArgs` for clap, and
//!   extracts positional URI/path-shaped tokens into `Targets`. Tokens that
//!   are neither flags nor path-shaped stay in `CliArgs` so clap still reports
//!   an unknown verb.
//! - `Forwarded(<Args>) -> Vec<Target>`: parses argv forwarded by a second
//!   instance (`Args` excludes the program name). Flags and `Open` are
//!   dropped; values of `--Folder` / `-F` / `--Workspace` are extracted as
//!   targets too, so `Mountain Open --Folder <dir>` forwarded to a running
//!   primary opens that folder.
//! - `Absolutize(<Args>) -> Vec<String>`: converts relative path arguments to
//!   absolute paths against the current working directory before forwarding,
//!   leaving URIs and flags untouched.
//! - `MUST` treat `file://` tokens as `Uri` (the router decodes them); Windows
//!   drive paths (`C:\...`) are not URIs because the scheme check requires
//!   `://`.
//!
//! ## Limits
//!
//! - Relative paths are resolved against the process's current working
//!   directory at parse time (for `Fn`) or at forward time (for `Absolutize`).
//! - Non-Unicode `OsString` arguments become lossy strings when forwarded.
//! - A bare word with no extension, separator or existing path (`foo`) is not
//!   a target; it stays with clap as an unknown argument.
//! - Does not validate that a path exists; the router reports emit failures.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// One external target extracted from argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
	/// A filesystem path (file, directory or `.code-workspace`).
	Path(PathBuf),

	/// A URI with a `scheme://` prefix.
	Uri(String),
}

/// The argv split consumed by `Entry::Parse::Fn`.
pub struct Outcome {
	/// Arguments kept for the clap parser (program name included).
	pub CliArgs:Vec<OsString>,

	/// File and URI targets extracted from positional arguments.
	pub Targets:Vec<Target>,
}

/// Splits argv into clap arguments and deep-link targets.
pub fn Fn(Argv:&[OsString]) -> Outcome {
	let mut CliArgs:Vec<OsString> = Vec::new();

	let mut Targets:Vec<Target> = Vec::new();

	if let Some(First) = Argv.first() {
		CliArgs.push(First.clone());
	}

	let mut ExpectValue = false;

	let mut AfterDoubleDash = false;

	for Token in Argv.iter().skip(1) {
		let Text = Token.to_string_lossy();

		if AfterDoubleDash {
			match Classify(&Text) {
				Some(Target) => Targets.push(Target),

				None => CliArgs.push(Token.clone()),
			}

			continue;
		}

		if ExpectValue {
			CliArgs.push(Token.clone());

			ExpectValue = false;

			continue;
		}

		if Text == "--" {
			AfterDoubleDash = true;

			continue;
		}

		if Text == "--Folder" || Text == "-F" || Text == "--Workspace" {
			CliArgs.push(Token.clone());

			ExpectValue = true;

			continue;
		}

		if Text.starts_with("--Folder=")
			|| Text.starts_with("--Workspace=")
			|| (Text.starts_with("-F") && Text.len() > 2)
		{
			CliArgs.push(Token.clone());

			continue;
		}

		if Text == "Open" {
			CliArgs.push(Token.clone());

			continue;
		}

		if Text.starts_with('-') {
			CliArgs.push(Token.clone());

			continue;
		}

		match Classify(&Text) {
			Some(Target) => Targets.push(Target),

			None => CliArgs.push(Token.clone()),
		}
	}

	Outcome { CliArgs, Targets }
}

/// Parses argv forwarded by a second instance into targets.
pub fn Forwarded(Args:&[String]) -> Vec<Target> {
	let mut Targets:Vec<Target> = Vec::new();

	let mut ExpectValue = false;

	for Text in Args {
		if ExpectValue {
			if let Some(Target) = Classify(Text) {
				Targets.push(Target);
			}

			ExpectValue = false;

			continue;
		}

		if Text == "--Folder" || Text == "-F" || Text == "--Workspace" {
			ExpectValue = true;

			continue;
		}

		if let Some(Rest) = Text
			.strip_prefix("--Folder=")
			.or_else(|| Text.strip_prefix("--Workspace="))
		{
			if let Some(Target) = Classify(Rest) {
				Targets.push(Target);
			}

			continue;
		}

		if Text.len() > 2 {
			if let Some(Rest) = Text.strip_prefix("-F") {
				if let Some(Target) = Classify(Rest) {
					Targets.push(Target);
				}

				continue;
			}
		}

		if Text == "Open" || Text == "--" || Text.starts_with('-') {
			continue;
		}

		if let Some(Target) = Classify(Text) {
			Targets.push(Target);
		}
	}

	Targets
}

/// Converts relative path arguments to absolute paths before forwarding.
pub fn Absolutize(Args:&[OsString]) -> Vec<String> {
	let Cwd = std::env::current_dir().ok();

	let mut Out:Vec<String> = Vec::new();

	let mut ExpectValue = false;

	let mut AfterDoubleDash = false;

	for Token in Args {
		let Text = Token.to_string_lossy().into_owned();

		if AfterDoubleDash {
			Out.push(AbsolutizeValue(&Text, Cwd.as_deref()));

			continue;
		}

		if ExpectValue {
			Out.push(AbsolutizeValue(&Text, Cwd.as_deref()));

			ExpectValue = false;

			continue;
		}

		if Text == "--" {
			AfterDoubleDash = true;

			Out.push(Text);

			continue;
		}

		if Text == "--Folder" || Text == "-F" || Text == "--Workspace" {
			Out.push(Text);

			ExpectValue = true;

			continue;
		}

		if let Some(Rest) = Text.strip_prefix("--Folder=") {
			Out.push(format!(
				"--Folder={}",
				AbsolutizeValue(Rest, Cwd.as_deref())
			));

			continue;
		}

		if let Some(Rest) = Text.strip_prefix("--Workspace=") {
			Out.push(format!(
				"--Workspace={}",
				AbsolutizeValue(Rest, Cwd.as_deref())
			));

			continue;
		}

		if Text.len() > 2 {
			if let Some(Rest) = Text.strip_prefix("-F") {
				Out.push(format!(
					"-F{}",
					AbsolutizeValue(Rest, Cwd.as_deref())
				));

				continue;
			}
		}

		if Text == "Open" || Text.starts_with('-') {
			Out.push(Text);

			continue;
		}

		Out.push(AbsolutizeValue(&Text, Cwd.as_deref()));
	}

	Out
}

/// Absolutises one token when it is a relative, path-shaped value.
fn AbsolutizeValue(Token:&str, Cwd:Option<&Path>) -> String {
	if IsUri(Token) {
		return Token.to_string();
	}

	let Raw = Path::new(Token);

	if Raw.is_absolute() || !LooksLikePath(Token) {
		return Token.to_string();
	}

	match Cwd {
		Some(Cwd) => Cwd.join(Raw).to_string_lossy().into_owned(),

		None => Token.to_string(),
	}
}

/// Whether `Token` carries a `scheme://` prefix with a valid scheme name.
fn IsUri(Token:&str) -> bool {
	let Some(Pos) = Token.find("://") else {
		return false;
	};

	if Pos == 0 {
		return false;
	}

	let Scheme = &Token[..Pos];

	let mut Chars = Scheme.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() => {},

		_ => return false,
	}

	Chars.all(|Each| {
		Each.is_ascii_alphanumeric() || matches!(Each, '+' | '-' | '.')
	})
}

/// Whether `Token` looks like a filesystem path even when it does not exist
/// yet (contains a separator, starts with `.` / `~`, has a drive prefix or an
/// extension, or exists on disk).
fn LooksLikePath(Token:&str) -> bool {
	if Token.is_empty() {
		return false;
	}

	let Raw = Path::new(Token);

	if Raw.exists() {
		return true;
	}

	if Token.contains('/') || Token.contains('\\') {
		return true;
	}

	if Token.starts_with('.') || Token.starts_with('~') {
		return true;
	}

	let Bytes = Token.as_bytes();

	if Bytes.len() >= 2
		&& Bytes[0].is_ascii_alphabetic()
		&& Bytes[1] == b':'
	{
		return true;
	}

	Raw.extension().is_some()
}

/// Classifies one positional token as a target, absolutising relative paths.
fn Classify(Token:&str) -> Option<Target> {
	if Token.is_empty() {
		return None;
	}

	if IsUri(Token) {
		return Some(Target::Uri(Token.to_string()));
	}

	if !LooksLikePath(Token) {
		return None;
	}

	let Raw = PathBuf::from(Token);

	let Path = if Raw.is_absolute() {
		Raw
	} else {
		std::env::current_dir()
			.map(|Cwd| Cwd.join(&Raw))
			.unwrap_or(Raw)
	};

	Some(Target::Path(Path))
}
