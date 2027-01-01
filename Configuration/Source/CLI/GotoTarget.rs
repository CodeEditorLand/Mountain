//! # CLI::GotoTarget: parse one `FILE(:LINE(:CHARACTER))` goto specification
//!
//! ## Contract
//!
//! - `Struct`: one goto target: an absolute `Path` and optional 1-based `Line`
//!   and `Character`.
//! - `Parse(<Spec>) -> Result<Struct, String>`: splits up to two trailing
//!   numeric `:LINE` / `:CHARACTER` segments from the path, absolutises a
//!   relative path against the current working directory, treats `0` as absent,
//!   and refuses an empty spec, a trailing non-numeric segment or a colon
//!   inside the path with the `FILE(:LINE(:CHARACTER))` shape error (mechanism:
//!   `Result`).
//! - `Absolutize(<Spec>, <CWD>) -> String`: rewrites only the path portion of
//!   one spec against `CWD` and keeps a malformed spec unchanged so the primary
//!   parser reports it.
//!
//! ## Limits
//!
//! - Paths with a literal colon beyond a Windows drive prefix are refused
//!   (matching VS Code's `--goto` shape), so URIs are not goto targets.
//! - Does not validate that the file exists or that the line/character fit it.

/// One goto target: an absolute path with an optional 1-based position.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CLIGotoTargetRow {
	/// Absolute filesystem path the goto opens.
	pub Path: PathBuf,

	/// 1-based line to place the cursor on, when the spec named one.
	pub Line: Option<u32>,

	/// 1-based character within the line, when the spec named one.
	pub Character: Option<u32>,
}

/// Parses one `FILE(:LINE(:CHARACTER))` specification.
///
/// # Errors
///
/// Returns a shape error when the spec is empty, the path is empty, a trailing
/// segment is not numeric, the position overflows `u32`, or a colon remains
/// inside the path.
pub fn Parse(Spec: &str) -> Result<CLIGotoTargetRow, String> {
	let Trimmed = Spec.trim();

	if Trimmed.is_empty() {
		return Err(String::from(
			"--Goto expects FILE(:LINE(:CHARACTER)): the value is empty",
		));
	}

	let (RawPath, Line, Character) = Split(Trimmed)?;

	if RawPath.is_empty() {
		return Err(format!(
			"--Goto expects FILE(:LINE(:CHARACTER)): `{Trimmed}` has no file path"
		));
	}

	let Path = PathBuf::from(&RawPath);

	let Path = if Path.is_absolute() {
		Path
	} else {
		std::env::current_dir().map(|CWD| CWD.join(&Path)).unwrap_or(Path)
	};

	Ok(CLIGotoTargetRow { Path, Line, Character })
}

/// Absolutises the path portion of one goto spec against `CWD`; a malformed
/// spec is returned unchanged so the primary parser reports the shape error.
pub fn Absolutize(Spec: &str, CWD: Option<&Path>) -> String {
	let Some(CWD) = CWD else {
		return Spec.to_string();
	};

	match Split(Spec.trim()) {
		Ok((RawPath, Line, Character)) => {
			let Path = Path::new(&RawPath);

			let mut Text = if Path.is_absolute() {
				RawPath
			} else {
				CWD.join(Path).to_string_lossy().into_owned()
			};

			if let Some(Line) = Line {
				Text.push_str(&format!(":{Line}"));

				if let Some(Character) = Character {
					Text.push_str(&format!(":{Character}"));
				}
			}

			Text
		},

		Err(_) => Spec.to_string(),
	}
}

/// Splits `FILE(:LINE(:CHARACTER))` into its path text and optional position.
fn Split(Spec: &str) -> Result<(String, Option<u32>, Option<u32>), String> {
	let Bytes = Spec.as_bytes();

	// A Windows drive prefix (`C:`) is part of the path, not a position
	// separator.
	let Start = if Bytes.len() >= 2
		&& Bytes[0].is_ascii_alphabetic()
		&& Bytes[1] == b':'
	{
		2
	} else {
		0
	};

	let mut Colons: Vec<usize> = Vec::new();

	for (Index, Byte) in Bytes.iter().enumerate().skip(Start) {
		if *Byte == b':' {
			Colons.push(Index);
		}
	}

	let mut PathEnd = Spec.len();

	let mut Values: Vec<u32> = Vec::new();

	let mut Index = Colons.len();

	while Index > 0 && Values.len() < 2 {
		let Position = Colons[Index - 1];

		let Tail = &Spec[Position + 1..PathEnd];

		if Tail.is_empty() {
			// The `FILE:LINE:` shape allows one trailing colon.
			PathEnd = Position;

			Index -= 1;

			continue;
		}

		if !Tail.bytes().all(|Byte| Byte.is_ascii_digit()) {
			return Err(format!(
				"--Goto expects FILE(:LINE(:CHARACTER)): `{Spec}`"
			));
		}

		let Number: u32 = Tail.parse().map_err(|_| {
			format!("--Goto line/character out of range: `{Spec}`")
		})?;

		Values.push(Number);

		PathEnd = Position;

		Index -= 1;
	}

	if Colons.iter().any(|Position| *Position < PathEnd && *Position >= Start) {
		return Err(format!(
			"--Goto expects FILE(:LINE(:CHARACTER)): `{Spec}` has a colon inside the path"
		));
	}

	let (Line, Character) = match Values.len() {
		0 => (None, None),

		1 => (Some(Values[0]), None),

		_ => (Some(Values[1]), Some(Values[0])),
	};

	Ok((
		Spec[..PathEnd].to_string(),
		Line.filter(|Value| *Value > 0),
		Character.filter(|Value| *Value > 0),
	))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn splits_file_line_and_character() {
		assert_eq!(
			Split("C:\\foo\\bar:33:34").unwrap(),
			(String::from("C:\\foo\\bar"), Some(33), Some(34))
		);

		assert_eq!(
			Split("/foo/bar:33").unwrap(),
			(String::from("/foo/bar"), Some(33), None)
		);

		assert_eq!(
			Split("C:\\foo\\bar").unwrap(),
			(String::from("C:\\foo\\bar"), None, None)
		);
	}

	#[test]
	fn refuses_a_malformed_position_or_colon_path() {
		assert!(Split("foo:abb").is_err());

		assert!(Split("foo:10:5:6").is_err());

		assert!(Parse("").is_err());

		assert!(Parse(":10").is_err());
	}

	#[test]
	fn zero_position_is_absent_and_paths_absolutise() {
		let Target = Parse("relative-file:0").unwrap();

		assert!(Target.Path.is_absolute());

		assert!(Target.Path.ends_with("relative-file"));

		assert_eq!(Target.Line, None);

		let Absolutized =
			Absolutize("relative-file:33", Some(Path::new("base")));

		assert!(Absolutized.ends_with("relative-file:33"));
	}
}

use std::path::{Path, PathBuf};
