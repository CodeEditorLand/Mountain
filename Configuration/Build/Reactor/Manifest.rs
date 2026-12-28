//! # Build::Reactor::Manifest: the content-addressed unit records under OUT_DIR
//!
//! ## Contract
//!
//! - `Entry`: one record row — the unit digest that produced `Output`.
//! - `Root(Target) -> PathBuf`: `<Target>/land-build-reactor`, the shared
//!   `Hosted::Cache::Manager` root for this cache.
//! - `Read(Root, Target) -> BTreeMap<String, Entry>`: every valid manager entry
//!   under namespace `mountain-script` (producer `FORMAT`, source the unit
//!   digest, payload `{ Unit, Output }`) whose unit and output digests are
//!   canonical, whose `Unit` equals the envelope source and whose relative path
//!   maps safely below `Target`; missing, corrupt or malformed records read as
//!   absent (every such unit re-transpiles).
//! - `Write(Root, Entries) -> io::Result<()>`: evict manager entries whose
//!   relative path is no longer produced, publish every row through
//!   `Manager::Write` (atomic temp-sibling rename), then collect corrupt
//!   entries and stale `.land-cache-*` temp files. Errors propagate so the
//!   caller leaves outputs untouched when the manifest cannot be committed.
//!
//! ## Limits
//!
//! - The retired `manifest.tsv` is an inert unknown file; the manager owns
//!   entry identity, atomic replacement and temp sweeping.

/// Record/key format version and manager producer identity.
const FORMAT:&str = "land-script-reactor/2";

/// Cache namespace in `Hosted::Cache::Manager`.
const NAMESPACE:&str = "mountain-script";

/// One record row: the unit digest that produced `Output`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct Entry {

	pub(super) Unit:String,

	pub(super) Output:String,
}

/// The manager root inside the build script's target directory.
pub(super) fn Root(Target:&Path) -> PathBuf {

	Target.join("land-build-reactor")
}

/// The shared manager over `Root` with no record count, age or byte cap.
fn Manager_For(Root:&Path) -> Hosted::Cache::Manager::Manager {

	let Limits = Hosted::Cache::Limits {
		Temp_Grace:std::time::Duration::from_secs(300),

		Max_Entries:0,

		Max_Age:None,

		Max_Bytes:None,

		..Hosted::Cache::Limits::default()
	};

	Hosted::Cache::Manager::Manager::New(
		Root,

		Hosted::Cache::Policy::Struct::Persistent().With_Limits(Limits),
	)
}

/// The manager key for one relative script path and unit digest.
fn Key_Of(Rel:&str, Unit:&str) -> Result<Hosted::Cache::Key::Key, String> {

	Hosted::Cache::Key::Key::Of(NAMESPACE, Rel, FORMAT, Unit)
}

/// Read the manifest as a relative-path map; missing or malformed records are
/// absent and every such unit re-transpiles.
pub(super) fn Read(Root:&Path, Target:&Path) -> BTreeMap<String, Entry> {

	let Manager = Manager_For(Root);

	let mut Entries = BTreeMap::new();

	for Envelope in Manager.Entries() {
		if Envelope.Namespace != NAMESPACE || Envelope.Producer != FORMAT {
			continue;
		}

		let Ok(Row) = serde_json::from_value::<Entry>(Envelope.Payload.clone())

		else {
			continue;
		};

		if !Hosted::Digest::Is_Canonical::Fn(&Row.Unit)

			|| !Hosted::Digest::Is_Canonical::Fn(&Row.Output)

			|| Row.Unit != Envelope.Source
		{
			continue;
		}

		if Output_Path(&Envelope.Name, Target).is_none() {
			continue;
		}

		Entries.insert(Envelope.Name, Row);
	}

	Entries
}

/// Replace the manifest: evict rows no longer produced, publish every row
/// atomically through the shared manager and sweep corrupt entries and stale
/// temp files.
pub(super) fn Write(
	Root:&Path,

	Entries:&BTreeMap<String, Entry>,
) -> std::io::Result<()> {

	let Manager = Manager_For(Root);

	for Envelope in Manager.Entries() {
		if Envelope.Namespace != NAMESPACE || Envelope.Producer != FORMAT {
			continue;
		}

		if Entries.contains_key(&Envelope.Name) {
			continue;
		}

		if let Ok(Key) = Hosted::Cache::Key::Key::Of(
			&Envelope.Namespace,

			&Envelope.Name,

			&Envelope.Producer,

			&Envelope.Source,
		) {
			let _ = Manager.Evict(&Key);
		}
	}

	for (Rel, Row) in Entries {
		let Key = Key_Of(Rel, &Row.Unit).map_err(|Cause| {
			std::io::Error::new(std::io::ErrorKind::Other, Cause)
		})?;

		Manager.Write(&Key, Row).map_err(|Cause| {
			std::io::Error::new(std::io::ErrorKind::Other, Cause)
		})?;
	}

	let _ = Manager.Collect();

	Ok(())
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

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};
