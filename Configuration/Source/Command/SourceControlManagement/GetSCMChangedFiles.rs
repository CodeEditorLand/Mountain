//! # LibraryMountain::Command::SourceControlManagement::GetSCMChangedFiles: changed files command
//!
//! ## Contract
//!
//! - `GetSCMChangedFiles(State, ProviderIdentifier) -> Result<Value, String>`:
//!   runs `git status --porcelain=v1` via `RunGit` and returns `{ files,
//!   repository }` with one row per changed path: `path`, `status`, `staged`,
//!   `unstaged`, `untracked`.
//! - `MUST` derive `staged` from a non-space, non-`?` first status column,
//!   `unstaged` from a non-space second column, and `untracked` from `??`.
//! - `MUST` name the new path for rename/copy rows (`old -> new`).
//! - `MUST` unquote C-style quoted paths emitted by git and recognise the
//!   rename arrow only outside a quoted path (mechanism: `RenameTarget` then
//!   `Unquote`).
//! - Refuses a missing workspace folder via `RepositoryCwd`, `RunGit` failures,
//!   and a non-zero git exit with git's stderr (or `git status exited with code
//!   <N>` when stderr is empty) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `RepositoryCwd`.
//! - Skips lines shorter than three bytes and rows whose path is empty.
//! - A malformed quoted path (no closing quote) is returned with its quotes
//!   intact rather than refused.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Command::SourceControlManagement::RepositoryCwd,
	IPC::WindServiceHandlers::Git::Shared::RunGit,
	dev_log,
};

#[command]
/// Lists changed paths of the open repository from `git status
/// --porcelain=v1`.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero.
pub async fn GetSCMChangedFiles(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading changed files for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec!["status".into(), "--porcelain=v1".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:changed", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git status exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Files:Vec<Value> = Stdout
		.lines()
		.filter(|Line| Line.len() >= 3)
		.filter_map(|Line| {
			let Bytes = Line.as_bytes();

			let Staged = Bytes[0] != b' ' && Bytes[0] != b'?';

			let Unstaged = Bytes[1] != b' ';

			let Untracked = Bytes[0] == b'?' && Bytes[1] == b'?';

			let Status =
				String::from_utf8_lossy(&Bytes[..2]).trim().to_string();

			// Renames/copies carry `old -> new`; the row names the new path.
			let Path = Unquote(RenameTarget(Line[3..].trim()));

			match Path.is_empty() {
				true => None,

				false => {
					Some(json!({
						"path": Path,
						"staged": Staged,
						"status": Status,
						"unstaged": Unstaged,
						"untracked": Untracked,
					}))
				},
			}
		})
		.collect();

	Ok(json!({ "files": Files, "repository": Cwd }))
}

/// Returns the new path of one porcelain path field, or the field itself when
/// it is not a rename/copy pair. A quoted path may itself contain ` -> `, so
/// the arrow is only recognised outside a C-style quoted field.
fn RenameTarget(RawPath:&str) -> &str {
	let Trimmed = RawPath.trim();

	if Trimmed.starts_with('"') {
		if let Some(End) = ClosingQuote(Trimmed) {
			let Rest = Trimmed[End + 1..].trim_start();

			if let Some(After) = Rest.strip_prefix("->") {
				return After.trim();
			}
		}

		return Trimmed;
	}

	match Trimmed.split_once(" -> ") {
		Some((_, New)) => New.trim(),

		None => Trimmed,
	}
}

/// Index of the closing `"` of a C-style quoted path, honouring backslash
/// escapes.
fn ClosingQuote(Quoted:&str) -> Option<usize> {
	let mut Escaped = false;

	for (Index, Char) in Quoted.char_indices().skip(1) {
		if Escaped {
			Escaped = false;
		} else if Char == '\\' {
			Escaped = true;
		} else if Char == '"' {
			return Some(Index);
		}
	}

	None
}

/// Unquotes one git C-style quoted path, decoding backslash escapes and octal
/// byte sequences; an unquoted or malformed path is returned unchanged.
fn Unquote(Path:&str) -> String {
	let Some(Inner) =
		Path.strip_prefix('"').and_then(|Rest| Rest.strip_suffix('"'))
	else {
		return Path.to_string();
	};

	let mut Bytes:Vec<u8> = Vec::with_capacity(Inner.len());

	let mut Chars = Inner.chars().peekable();

	while let Some(Char) = Chars.next() {
		if Char != '\\' {
			let mut Buffer = [0u8; 4];

			Bytes.extend_from_slice(Char.encode_utf8(&mut Buffer).as_bytes());

			continue;
		}

		match Chars.next() {
			Some('a') => Bytes.push(0x07),

			Some('b') => Bytes.push(0x08),

			Some('t') => Bytes.push(b'\t'),

			Some('n') => Bytes.push(b'\n'),

			Some('v') => Bytes.push(0x0B),

			Some('f') => Bytes.push(0x0C),

			Some('r') => Bytes.push(b'\r'),

			Some('"') => Bytes.push(b'"'),

			Some('\\') => Bytes.push(b'\\'),

			Some(First) if First.is_digit(8) => {
				let mut Value = First.to_digit(8).unwrap_or(0);

				for _ in 0..2 {
					match Chars.peek().and_then(|Next| Next.to_digit(8)) {
						Some(Digit) => {
							Value = Value * 8 + Digit;

							Chars.next();
						},

						None => break,
					}
				}

				Bytes.push((Value & 0xFF) as u8);
			},

			Some(Other) => {
				let mut Buffer = [0u8; 4];

				Bytes.extend_from_slice(
					Other.encode_utf8(&mut Buffer).as_bytes(),
				);
			},

			None => Bytes.push(b'\\'),
		}
	}

	String::from_utf8_lossy(&Bytes).into_owned()
}
