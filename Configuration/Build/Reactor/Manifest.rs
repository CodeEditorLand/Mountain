//! # Build::Reactor::Manifest: the content-addressed unit manifest under OUT_DIR

/// One manifest row: the unit digest that produced `Output`.
#[derive(Clone)]
pub(super) struct Entry {

	pub(super) Unit:String,

	pub(super) Output:String,
}

/// The manifest file inside the reactor's cache directory.
pub(super) fn Path(Target:&Path) -> PathBuf {

	Target.join("land-build-reactor").join("manifest.tsv")
}

/// Read the manifest, treating a missing or malformed file as empty (every
/// unit re-transpiles and the manifest is rewritten).
pub(super) fn Read(At:&Path, Target:&Path) -> BTreeMap<String, Entry> {

	let Ok(Text) = std::fs::read_to_string(At) else {
		return BTreeMap::new();
	};

	let mut Entries = BTreeMap::new();

	for Line in Text.lines() {
		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let mut Parts = Line.splitn(3, '\t');

		let (Some(Unit), Some(Output), Some(Rel)) =
			(Parts.next(), Parts.next(), Parts.next())

		else {
			continue;
		};

		if !Is_Digest(Unit) || !Is_Digest(Output) {
			continue;
		}

		if Output_Path(Rel, Target).is_none() {
			continue;
		}

		Entries.insert(
			Rel.to_string(),

			Entry { Unit:Unit.to_string(), Output:Output.to_string() },
		);
	}

	Entries
}

/// Write the manifest atomically, sorted by relative path; identical bytes are
/// left untouched.
pub(super) fn Write(
	At:&Path,

	Entries:&BTreeMap<String, Entry>,
) -> std::io::Result<()> {

	let mut Text = String::from("# land-script-reactor manifest v1\n");

	for (Rel, Entry) in Entries {
		Text.push_str(&Entry.Unit);

		Text.push('\t');

		Text.push_str(&Entry.Output);

		Text.push('\t');

		Text.push_str(Rel);

		Text.push('\n');
	}

	if std::fs::read_to_string(At).ok().as_deref() == Some(Text.as_str()) {
		return Ok(());
	}

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent)?;
	}

	let Temp = At.with_file_name(format!(
		".manifest.tsv.land-build-tmp-{}",

		std::process::id()
	));

	std::fs::write(&Temp, Text.as_bytes())?;

	match std::fs::rename(&Temp, At) {
		Ok(()) => Ok(()),

		Err(Why) => {
			let _ = std::fs::remove_file(&Temp);

			Err(Why)
		},
	}
}

/// Map a manifest-relative source path to its output under `Target`, refusing
/// anything that could escape `Target`.
pub(super) fn Output_Path(Rel:&str, Target:&Path) -> Option<PathBuf> {

	if Rel.is_empty()

		|| Rel.starts_with('/')

		|| Rel.contains('\\')

		|| Rel.contains(':')

	{
		return None;
	}

	let mut Out = Target.to_path_buf();

	let mut Parts = Rel.split('/').peekable();

	while let Some(Part) = Parts.next() {
		if Part.is_empty() || Part == "." || Part == ".." {
			return None;
		}

		if Parts.peek().is_none() {
			// Last component: swap the `.ts`/`.cts` extension for `.js`.
			let Stem = Path::new(Part).file_stem()?.to_str()?;

			Out.push(format!("{Stem}.js"));
		} else {
			Out.push(Part);
		}
	}

	Some(Out)
}

/// A 64-character lower-case hex SHA-256.
fn Is_Digest(Value:&str) -> bool {

	Value.len() == 64
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
}

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};
