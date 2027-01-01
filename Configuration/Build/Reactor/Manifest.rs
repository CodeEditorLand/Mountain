//! # Build::Reactor::Manifest: the content-addressed unit records under OUT_DIR
//!
//! ## Contract
//!
//! - `Entry`: one record row — the unit digest that produced `Output`.
//! - `Root(Target) -> PathBuf`: `Hosted::Cache::Layout::Directory(Target,
//!   Kind::Mountain_Script)`, i.e.
//!   `<Hosted::Cache::Shared::Root(Target)>/land-build-reactor` (the main
//!   checkout's shared `Target/build-reactor/land-build-reactor` for linked
//!   worktrees and build profiles), the shared `Hosted::Cache::Manager` root
//!   for this cache.
//! - `Read(Root, Target) -> BBTreeMap<String, Entry>`: every valid manager
//!   entry under namespace `mountain-script` (producer `FORMAT`, source the
//!   unit digest, payload `{ Unit, Output }`) whose unit and output digests are
//!   canonical, whose `Unit` equals the envelope source and whose relative path
//!   maps safely below `Target`; missing, corrupt or malformed records read as
//!   absent (every such unit re-transpiles).
//! - `Write(Root, Entries) -> io::Result<()>`: publish every row through
//!   `Manager::Write` (atomic temp-sibling rename), then run the shared
//!   `Hosted::Cache::Collect::Run` policy with a dead-row predicate evicting
//!   manager entries whose relative path is no longer produced, sweeping
//!   corrupt entries and stale temp files and updating the shared metadata
//!   summary. Errors propagate so the caller leaves outputs untouched when the
//!   manifest cannot be committed.
//!
//! ## Limits
//!
//! - The retired `manifest.tsv` is an inert unknown file; the manager owns
//!   entry identity, atomic replacement, shared limits
//!   (`Hosted::Cache::Layout::Limits(Kind::Mountain_Script)`, environment
//!   prefix `LAND_MOUNTAIN_SCRIPT_CACHE`) and shared collection/temp sweeping.

/// Record/key format version and manager producer identity.
const FORMAT: &str = "land-script-reactor/2";

/// Cache namespace in `Hosted::Cache::Manager`.
const NAMESPACE: &str = "mountain-script";

/// One record row: the unit digest that produced `Output`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct Entry {
	pub(super) Unit: String,

	pub(super) Output: String,
}

/// The shared layout root for the script-transpile manifest cache.
pub(super) fn Root(Target: &Path) -> PathBuf {
	Hosted::Cache::Layout::Directory(
		Target,
		Hosted::Cache::Layout::Kind::Mountain_Script,
	)
}

/// The shared manager over `Root` with the family's shared layout limits.
fn Manager_For(Root: &Path) -> Hosted::Cache::Manager::Manager {
	Hosted::Cache::Manager::Manager::New(
		Root,
		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(
			Hosted::Cache::Layout::Limits(
				Hosted::Cache::Layout::Kind::Mountain_Script,
			),
		),
	)
}

/// The manager key for one relative script path and unit digest.
fn Key_Of(Rel: &str, Unit: &str) -> Result<Hosted::Cache::Key::Key, String> {
	Hosted::Cache::Key::Key::Of(NAMESPACE, Rel, FORMAT, Unit)
}

/// Read the manifest as a relative-path map; missing or malformed records are
/// absent and every such unit re-transpiles.
pub(super) fn Read(Root: &Path, Target: &Path) -> BBTreeMap<String, Entry> {
	let Manager = Manager_For(Root);

	let mut Entries = BBTreeMap::new();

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

/// Replace the manifest: publish every row atomically through the shared
/// manager, then evict rows no longer produced through the shared collection
/// policy and sweep corrupt entries and stale temp files.
pub(super) fn Write(
	Root: &Path,

	Entries: &BBTreeMap<String, Entry>,
) -> std::io::Result<()> {
	let Manager = Manager_For(Root);

	for (Rel, Row) in Entries {
		let Key = Key_Of(Rel, &Row.Unit).map_err(|Cause| {
			std::io::Error::new(std::io::ErrorKind::Other, Cause)
		})?;

		Manager.Write(&Key, Row).map_err(|Cause| {
			std::io::Error::new(std::io::ErrorKind::Other, Cause)
		})?;
	}

	let Dead = |Envelope: &Hosted::Cache::Entry::Entry| -> bool {
		Envelope.Namespace == NAMESPACE
			&& Envelope.Producer == FORMAT
			&& !Entries.contains_key(&Envelope.Name)
	};

	let Content = |_Entries: &[Hosted::Cache::Entry::Entry]| {
		Hosted::Cache::Collect::Content::default()
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Content_Ref: &dyn Fn(
		&[Hosted::Cache::Entry::Entry],
	) -> Hosted::Cache::Collect::Content = &Content;

	let _ = Hosted::Cache::Collect::Run(
		&Manager,
		Hosted::Cache::Collect::Options {
			Label: Hosted::Cache::Layout::Kind::Mountain_Script.Directory(),

			Keep: None,

			Dead: Some(Dead_Ref),

			Content: Content_Ref,

			Sweep_Objects: false,

			Sweep_Trees: false,
		},
	);

	Ok(())
}

/// Map a manifest-relative source path to its output under `Target`, refusing
/// anything that could escape `Target`.
pub(super) fn Output_Path(Rel: &str, Target: &Path) -> Option<PathBuf> {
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
