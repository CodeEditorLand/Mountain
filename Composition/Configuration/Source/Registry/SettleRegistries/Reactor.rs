//! # MountainComposition::Registry::SettleRegistries::Reactor: content-addressed memoization for registry settlement
//!
//! ## Contract
//!
//! - `Run(Stage, Knowledge, Generated, Outputs, Directives, Execute)`: with
//!   `LAND_REACTOR_BUILD=1`, computes a content key over the stage name, the
//!   `Knowledge.redb` semantic fingerprint (the sealed canonical digest of
//!   every declared family table, read from the store metadata), the generator
//!   source fingerprint (every `Substrate/*/Source` tree, the Mountain build
//!   composition and the workspace manifests) and the output layout. On a key
//!   match whose outputs exist with the recorded SHA-256 digests, skips
//!   `Execute` and replays the recorded Cargo directives. Missing or differing
//!   outputs are repaired from the content-addressed objects recorded for that
//!   key; when an object is missing or corrupt, or the record is missing,
//!   malformed or unwritable, falls back to the unchanged `Execute` path.
//! - `MUST` leave the default (env unset) path byte-identical: `Run` calls
//!   `Execute` directly without reading or writing the cache.
//! - `MUST` never fail a build because cache I/O failed: a miss runs the
//!   existing emitter and the cache write is best effort.
//! - `MUST` never key on a partial source read: a present generator or extra
//!   input tree whose directory, entry, metadata or file cannot be read yields
//!   no key (`None`), so the stage runs `Execute` uncached; an absent tree
//!   contributes no files and keeps its existing empty tag.
//! - Records are typed `Hosted::Cache::Manager` entries under namespace
//!   `maintain-registry`, name the stage, producer `FORMAT` and source the
//!   stage key digest; output bytes live in the shared content-addressed
//!   `objects/<sha256>` store (`Hosted::Cache::Object`). A stage record is one
//!   slot per stage, replaced atomically through the manager.
//! - Cache location: `Hosted::Cache::Layout::Resolve(workspace,
//!   Kind::Registry)`: `LAND_REACTOR_REGISTRY_CACHE` when set (absolute or
//!   relative to the workspace root), else
//!   `<Hosted::Cache::Shared::Root>/registry-cache`.
//! - Only `rerun-if-changed` and `warning` directives added by the wrapped
//!   stage are recorded and replayed; a stage that adds any other directive
//!   kind is not cached.
//! - `MUST` serialize collection and last-used refreshes through the shared
//!   manager lock; entry publication is an atomic temp-sibling rename, so a
//!   busy lock never loses the output or blocks a record. A hit holds an
//!   advisory slot lease while repairing outputs from verified objects so a
//!   concurrent collection never evicts the slot or its objects under the
//!   repair; a miss holds the lease while storing objects and recording.
//! - After recording a miss, the shared `Hosted::Cache::Collect::Run` policy
//!   removes entries older than `LAND_REACTOR_REGISTRY_CACHE_MAX_AGE_SECS`
//!   (default 30 days), beyond `LAND_REACTOR_REGISTRY_CACHE_MAX_RECORDS`
//!   (default 64) or pushing referenced objects above
//!   `LAND_REACTOR_REGISTRY_CACHE_MAX_BYTES` (default 512 MiB), sweeps
//!   unreferenced canonical objects and stale temp files once older than the
//!   temp grace, and protects the just-recorded stage. A value of `0` disables
//!   the corresponding cap; lock wait/stale knobs keep the
//!   `LAND_REACTOR_REGISTRY_LOCK_MS` and `LAND_REACTOR_REGISTRY_LOCK_STALE_MS`
//!   names.
//! - `Run_With_Flagged` appends an optional extra input fingerprint to the key;
//!   Model stages use it for generator and source inputs outside the registry
//!   source set. The default-off path still calls `Execute` directly.
//! - Cache decisions record into the shared process-local
//!   `Hosted::Cache::Metrics::Shared()` (`Hit`, `Miss`, `Repair` on verified
//!   output repair, `Skip` when disabled, `Write` on a recorded miss,
//!   `Observe_Corrupt` on corrupt reads/payloads and `Pruned` from the
//!   collection pass), so `Performance::Metrics` observes registry cache
//!   behavior without a second counter set.
//!
//! ## Limits
//!
//! - Registry settlement reads only `Knowledge.redb`; generated Rest facts are
//!   not inputs. The store is fingerprinted semantically: the sealed canonical
//!   digest of every declared family table (`Metadata/<Projection>/digest`,
//!   written by the family writer in the same transaction as the rows), never
//!   file size, mtime or sampled bytes. A store that cannot be opened or has no
//!   declared family descriptors yields no key and the stage runs uncached.
//! - Registry outputs are `.rs` files whose Eliminate form is independent of
//!   the output path, so an object recorded for `Generated/<Name>` or
//!   `OUT_DIR/Expanded/<Name>` replays byte-identically at a new `OUT_DIR`
//!   (feature-set change).
//! - Per-table parallel render/fold lives in
//!   `Constructive::Registry::Fixpoint`; this wrapper memoizes whole stages and
//!   does not split that loop.
//! - Collection never deletes an object referenced by a parseable record in the
//!   same cache directory; an object referenced only by a corrupt or evicted
//!   record is removed once older than the temp grace and the next miss simply
//!   re-emits it. Deleting the cache directory is always safe (the next run is
//!   a miss).
//! - The manager lock is advisory and relies on `create_new` plus mtime-based
//!   stale detection; a process paused longer than the stale threshold can lose
//!   its lock, so cache writes stay best effort and records remain atomic.
//!
//! Because: re-rendering and re-folding every registry from the 357 MB store
//! dominates a build-script rerun whose inputs did not change, while the final
//! bytes are a pure function of those inputs.

/// Record and key format version. Bump when the key or record semantics change.
pub(crate) const FORMAT: &str = "land-registry-cache/2";

/// Manager namespace of registry stage records in the shared cache.
pub(crate) const NAMESPACE: &str = "maintain-registry";

/// The shared cache limits policy (`Hosted::Cache::Limits::Limits`).
pub(crate) use Hosted::Cache::Limits::Limits;

/// Read the registry cache knobs from the legacy environment names; malformed
/// values keep the shared defaults and zero disables the matching cap.
fn Limits_From_Env() -> Limits {
	let mut Out = Limits { Max_Entries: 64, ..Limits::default() };

	if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_LOCK_MS") {
		Out.Lock_Wait = std::time::Duration::from_millis(Value);
	}

	if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_LOCK_STALE_MS") {
		Out.Lock_Stale = std::time::Duration::from_millis(Value);
	}

	if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_CACHE_MAX_RECORDS") {
		Out.Max_Entries = Value as usize;
	}

	if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_CACHE_MAX_AGE_SECS") {
		Out.Max_Age =
			(Value > 0).then(|| std::time::Duration::from_secs(Value));
	}

	if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_CACHE_MAX_BYTES") {
		Out.Max_Bytes = (Value > 0).then_some(Value);
	}

	Out
}

/// Parse one unsigned environment knob; unset or malformed is `None`.
fn Env_U64(Name: &str) -> Option<u64> {
	Hosted::Environment::Read::String(Name)?.trim().parse::<u64>().ok()
}

/// Where one recorded output lives.
#[derive(
	Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub(crate) enum Place {
	/// `Generated/<Name>`: templates, expanded-only tables and routes.
	Generated,

	/// `OUT_DIR/Expanded/<Name>`: settled expanded forms.
	Expanded,
}

/// One output slot: where it goes and its file name.
pub(crate) type Slot = (Place, &'static str);

/// One recorded output: slot plus the final bytes' size and SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Output {
	pub(crate) Place: Place,

	pub(crate) Name: String,

	pub(crate) Size: u64,

	pub(crate) Digest: String,
}

/// One stage record: the key, answer, directives and outputs it produced.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Record {
	pub(crate) Key: String,

	pub(crate) Result: usize,

	pub(crate) Rerun: Vec<String>,

	pub(crate) Warnings: Vec<String>,

	pub(crate) Outputs: Vec<Output>,
}

/// Where the cache and the stage's output directories are.
#[derive(Clone)]
pub(crate) struct Context {
	pub(crate) Dir: PathBuf,

	pub(crate) Workspace: PathBuf,

	pub(crate) Generated: PathBuf,

	pub(crate) Expanded: PathBuf,

	/// Shared lock wait, age, count and referenced-object byte limits.
	pub(crate) Limits: Limits,
}

impl Context {
	/// Resolve the cache and output directories from the environment and the
	/// current directory; `None` when `OUT_DIR` is unset.
	pub(crate) fn Of(Generated: &Path) -> Option<Self> {
		let CWD = std::env::current_dir().ok()?;

		let Workspace = Hosted::File::Reads::Workspace_Root::Fn(&CWD).unwrap_or(CWD);

		let Dir = Hosted::Cache::Layout::Resolve(
			&Workspace,
			Hosted::Cache::Layout::Kind::Registry,
		);

		Some(Self {
			Dir,

			Workspace,

			Generated: Generated.to_path_buf(),

			Expanded: PathBuf::from(Hosted::Environment::Read::OS("OUT_DIR")?)
				.join("Expanded"),

			Limits: Limits_From_Env(),
		})
	}
}

/// Whether the reactor build cache is enabled for this process.
pub(crate) fn Enabled() -> bool { Hosted::Cache::Enabled::Fn() }

/// Print one cache decision to stderr when the reactor build is enabled.
fn Trace(Stage: &str, What: &str) {
	if Enabled() {
		Hosted::BestEffort_Stderr!(
			"[land-reactor-build] registry-cache {Stage}: {What}"
		);
	}
}

/// The outputs of `SettleExpandedRegistries`: every expanded-only table in
/// `Generated()`.
pub(crate) fn Expanded_Outputs() -> Vec<Slot> {
	Constructive::Emit::Settle::Expanded_Table::Expanded_Registries()
		.into_iter()
		.map(|(File, _)| (Place::Generated, File))
		.collect()
}

/// The outputs of `SettleRegistries`: every settled template plus
/// `Settlement.rs` in `Generated()`, then the same names expanded under
/// `OUT_DIR/Expanded`.
pub(crate) fn Settle_Outputs() -> Vec<Slot> {
	let mut Names: Vec<&'static str> =
		Constructive::Emit::Settle::Table::Registries()
			.into_iter()
			.map(|(File, ..)| File)
			.collect();

	Names.push("Settlement.rs");

	let mut Out: Vec<Slot> =
		Names.iter().map(|Name| (Place::Generated, *Name)).collect();

	Out.extend(Names.iter().map(|Name| (Place::Expanded, *Name)));

	Out
}

/// Memoize one registry settlement stage.
///
/// `Outputs` lists every file `Execute` is expected to write; `Execute` is the
/// unchanged emitter and returns its count.
///
/// # Errors
///
/// Returns `Execute`'s error unchanged; cache failures never produce an error.
pub(crate) fn Run(
	Stage: &str,

	Knowledge: &Path,

	Generated: &Path,

	Outputs: &[Slot],

	Directives: &mut Build,

	Execute: impl FnOnce(&mut Build) -> Result<usize, String>,
) -> Result<usize, String> {
	if !Enabled() {
		Hosted::Cache::Metrics::Shared().Skip();

		return Execute(Directives);
	}

	let Some(Context) = Context::Of(Generated) else {
		return Execute(Directives);
	};

	Run_With(&Context, Stage, Knowledge, Outputs, Directives, Execute)
}

/// `Run` with an explicit cache context; the testable core without env reads.
fn Run_With(
	Context: &Context,

	Stage: &str,

	Knowledge: &Path,

	Outputs: &[Slot],

	Directives: &mut Build,

	Execute: impl FnOnce(&mut Build) -> Result<usize, String>,
) -> Result<usize, String> {
	Run_With_Flagged(
		Context,
		Stage,
		Knowledge,
		Outputs,
		"",
		Directives,
		|Directives| Execute(Directives).map(|Answer| (Answer, true)),
	)
}

/// `Run_With` with an extra key fingerprint and a `cacheable` flag on the
/// answer. A stage that took a non-emitting fallback returns `false` and is
/// never recorded, so a later hit cannot skip its warning path.
pub(crate) fn Run_With_Flagged(
	Context: &Context,

	Stage: &str,

	Knowledge: &Path,

	Outputs: &[Slot],

	Extra: &str,

	Directives: &mut Build,

	Execute: impl FnOnce(&mut Build) -> Result<(usize, bool), String>,
) -> Result<usize, String> {
	let Slots: Vec<(Place, String)> = Outputs
		.iter()
		.map(|(Place, Name)| (*Place, (*Name).to_string()))
		.collect();

	let Some(Key) =
		Key_Of_Extra(Stage, Knowledge, &Context.Workspace, &Slots, Extra)
	else {
		Hosted::Cache::Metrics::Shared().Miss();

		return Execute(Directives).map(|(Answer, _)| Answer);
	};

	let Manager = Manager_For(Context);

	let Manager_Key = Manager_Key(Stage, &Key);

	if let Some(Manager_Key) = &Manager_Key {
		// Hold an advisory slot lease while reading and repairing so a
		// concurrent collection never evicts the slot or its objects under us.
		let _Lease = Manager.Lease(Manager_Key);

		match Manager.Read_Entry(Manager_Key) {
			Hosted::Cache::Manager::Read::Hit(Envelope) => {
				match Decode_Record(&Envelope) {
					Some(Record) if Record.Key == Key => {
						if let Some((Answer, Repaired)) =
							Try_Hit(Context, &Record, &Slots, Directives)
						{
							if Repaired == 0 {
								Hosted::Cache::Metrics::Shared().Hit();

								Trace(Stage, "hit");
							} else {
								Hosted::Cache::Metrics::Shared().Repair();

								Trace(
									Stage,
									&format!(
										"hit (repaired {Repaired} output(s))"
									),
								);
							}

							return Ok(Answer);
						}
					},

					Some(_) => {},

					None => {
						Hosted::Cache::Metrics::Shared().Observe_Corrupt();
					},
				}
			},

			Hosted::Cache::Manager::Read::Corrupt => {
				Hosted::Cache::Metrics::Shared().Observe_Corrupt();
			},

			_ => {},
		}
	}

	Hosted::Cache::Metrics::Shared().Miss();

	let Before = Directives.clone();

	let (Answer, Cacheable) = Execute(Directives)?;

	if !Cacheable {
		Trace(Stage, "miss (not cacheable)");

		return Ok(Answer);
	}

	match Delta_Of(&Before, Directives) {
		Some(Delta) => {
			let Some(Manager_Key) = &Manager_Key else {
				Trace(Stage, "miss (cache key invalid)");

				return Ok(Answer);
			};

			let _Lease = Manager.Lease(Manager_Key);

			if Capture(
				Context,
				&Manager,
				Manager_Key,
				&Key,
				&Slots,
				Answer,
				&Delta,
			) {
				Hosted::Cache::Metrics::Shared().Write();

				Collect(Context, &Manager, Manager_Key);

				Trace(Stage, "miss (recorded)");
			} else {
				Trace(Stage, "miss (not recorded)");
			}
		},

		None => Trace(Stage, "miss (uncacheable directives)"),
	}

	Ok(Answer)
}

/// Fingerprint of the generator sources, cached per process for one workspace.
fn Source_Tag(Workspace: &Path) -> Result<String, String> {
	static Cached: OnceLock<(PathBuf, Result<String, String>)> =
		OnceLock::new();

	let Known = Cached.get_or_init(|| {
		(Workspace.to_path_buf(), Source_Fingerprint(Workspace))
	});

	if Known.0 == Workspace {
		Known.1.clone()
	} else {
		Source_Fingerprint(Workspace)
	}
}

/// SHA-256 over every generator source tree, the Mountain build composition
/// and the manifests that pin dependency versions. An absent tree contributes
/// no files; an unreadable directory, entry, metadata or file is an error.
fn Source_Fingerprint(Workspace: &Path) -> Result<String, String> {
	let mut Material = Vec::new();

	let Substrate = Workspace.join("Substrate");

	let mut Crates: Vec<String> = Vec::new();

	match std::fs::read_dir(&Substrate) {
		Ok(Entries) => {
			for Entry in Entries {
				let Entry = Entry
					.map_err(|Why| format!("{}: {Why}", Substrate.display()))?;

				let Path = Entry.path();

				let Meta = std::fs::metadata(&Path)
					.map_err(|Why| format!("{}: {Why}", Path.display()))?;

				if Meta.is_dir() {
					if let Some(Name) = Entry.file_name().to_str() {
						Crates.push(Name.to_string());
					}
				}
			}
		},

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {},

		Err(Why) => return Err(format!("{}: {Why}", Substrate.display())),
	}

	Crates.sort();

	for Crate in &Crates {
		let Root = Substrate.join(Crate).join("Source");

		let Files = Collect_Tree(&Root)?;

		Hash_Tree(&mut Material, Crate, &Root, &Files)?;
	}

	let Root =
		Workspace.join("Element/Mountain/Composition/Configuration/Source");

	let Files = Collect_Tree(&Root)?;

	Hash_Tree(&mut Material, "Maintain::Mountain", &Root, &Files)?;

	let Mountain = Workspace
		.join("Element/Mountain/Composition/Configuration/Source/Library.rs");

	match Hosted::Digest::Stream::Read(&Mountain) {
		Ok((Digest, _)) => {
			Material.extend_from_slice(b"Maintain::Mountain::Root\0");

			Material.extend_from_slice(Digest.as_bytes());

			Material.push(b'\n');
		},

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {},

		Err(Why) => return Err(format!("{}: {Why}", Mountain.display())),
	}

	for Rel in ["Cargo.toml", "Cargo.lock", "Element/Maintain/Cargo.toml"] {
		let At = Workspace.join(Rel);

		match Hosted::Digest::Stream::Read(&At) {
			Ok((Digest, _)) => {
				Material.extend_from_slice(b"manifest\0");

				Material.extend_from_slice(Rel.as_bytes());

				Material.push(0);

				Material.extend_from_slice(Digest.as_bytes());

				Material.push(b'\n');
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {},

			Err(Why) => return Err(format!("{}: {Why}", At.display())),
		}
	}

	Ok(Hosted::Digest::Bytes::Fn(&Material))
}

/// Collect `.rs` paths below `Root`; an absent root is an empty tree while an
/// unreadable directory, entry or metadata is an error.
fn Collect_Tree(Root: &Path) -> Result<Vec<String>, String> {
	let mut Files = Vec::new();

	if let Err(Why) = Hosted::Cache::Collect_Sources::Fn(Root, Root, &mut Files)
	{
		let Absent = std::fs::metadata(Root)
			.err()
			.is_some_and(|Error| Error.kind() == std::io::ErrorKind::NotFound);

		if !Absent {
			return Err(Why);
		}

		Files.clear();
	}

	Files.sort();

	Ok(Files)
}

/// Mix one source tree's sorted file digests into `Material`.
fn Hash_Tree(
	Material: &mut Vec<u8>,

	Label: &str,

	Root: &Path,

	Files: &[String],
) -> Result<(), String> {
	for Rel in Files {
		let At = Root.join(Rel);

		let (Digest, _) = Hosted::Digest::Stream::Read(&At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		Material.extend_from_slice(Label.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Digest.as_bytes());

		Material.push(b'\n');
	}

	Ok(())
}

/// SHA-256 over extra generator inputs: every non-test `.rs` file under each
/// workspace-relative `Trees` entry and each workspace-relative `Files` entry.
/// Used by Model stages whose inputs live outside the registry source set. An
/// absent tree or file contributes nothing; an unreadable one is an error.
pub(crate) fn Extra_Fingerprint(
	Workspace: &Path,

	Trees: &[&str],

	Files: &[&str],
) -> Result<String, String> {
	let mut Material = Vec::new();

	for Tree in Trees {
		let Root = Workspace.join(Tree);

		Material.extend_from_slice(b"tree\0");

		Material.extend_from_slice(Tree.as_bytes());

		Material.push(0);

		let Found = Collect_Tree(&Root)?;

		Hash_Tree(&mut Material, Tree, &Root, &Found)?;
	}

	for Rel in Files {
		Material.extend_from_slice(b"file\0");

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		let At = Workspace.join(Rel);

		match Hosted::Digest::Stream::Read(&At) {
			Ok((Digest, _)) => {
				Material.extend_from_slice(Digest.as_bytes());

				Material.push(b'\n');
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {},

			Err(Why) => return Err(format!("{}: {Why}", At.display())),
		}
	}

	Ok(Hosted::Digest::Bytes::Fn(&Material))
}

/// Semantic fingerprint of the store: the sealed canonical digest of every
/// declared family table (`Metadata/<Projection>/digest`), read from one
/// read-only snapshot. Never file size, mtime or sampled bytes.
fn Store_Fingerprint(Knowledge: &Path) -> Option<String> {
	if !Knowledge.is_file() {
		return None;
	}

	let Snapshot = Store::Foundation::Family::Snapshot::Fn(Knowledge).ok()?;

	let mut Parts: Vec<String> = Vec::new();

	for One in Store::Foundation::Family::All::Fn() {
		let Some(Projection) = One.Projection() else {
			continue;
		};

		let Digest =
			Snapshot.Stored_Digest(&Projection).ok()?.unwrap_or_default();

		Parts.push(format!("{Projection}\t{Digest}"));
	}

	if Parts.is_empty() {
		return None;
	}

	Parts.sort();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Some(Hosted::Digest::Parts::Fn(&Refs))
}

/// The stage key: format, stage, store fingerprint, source fingerprint and the
/// ordered output slots.
#[cfg(test)]
fn Key_Of(
	Stage: &str,

	Knowledge: &Path,

	Workspace: &Path,

	Slots: &[(Place, String)],
) -> Option<String> {
	Key_Of_Extra(Stage, Knowledge, Workspace, Slots, "")
}

/// `Key_Of` plus an optional extra input fingerprint; an empty `Extra` leaves
/// registry keys byte-identical to the original format.
fn Key_Of_Extra(
	Stage: &str,

	Knowledge: &Path,

	Workspace: &Path,

	Slots: &[(Place, String)],

	Extra: &str,
) -> Option<String> {
	let Store = Store_Fingerprint(Knowledge)?;

	let Sources = Source_Tag(Workspace).ok()?;

	let mut Material = Vec::new();

	Material.extend_from_slice(FORMAT.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Stage.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Store.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Sources.as_bytes());

	Material.push(0);

	if !Extra.is_empty() {
		Material.extend_from_slice(b"extra\0");

		Material.extend_from_slice(Extra.as_bytes());

		Material.push(0);
	}

	for (Place, Name) in Slots {
		Material.push(match Place {
			Place::Generated => b'G',

			Place::Expanded => b'E',
		});

		Material.extend_from_slice(Name.as_bytes());

		Material.push(0);
	}

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// The shared manager for one registry-cache context.
pub(crate) fn Manager_For(
	Context: &Context,
) -> Hosted::Cache::Manager::Manager {
	Hosted::Cache::Manager::Manager::New(
		&Context.Dir,
		Hosted::Cache::Policy::CachePolicyRow::Persistent()
			.With_Limits(Context.Limits),
	)
}

/// The manager key of one stage record: namespace `maintain-registry`, name the
/// stage, producer `FORMAT` and source the stage key digest.
pub(crate) fn Manager_Key(
	Stage: &str,
	Key: &str,
) -> Option<Hosted::Cache::Key::Key> {
	Hosted::Cache::Key::Key::Of(NAMESPACE, Stage, FORMAT, Key).ok()
}

/// Decode one envelope's typed stage record; foreign namespace/producer,
/// malformed payloads, a mismatched key or invalid output rows are rejected.
pub(crate) fn Decode_Record(
	Envelope: &Hosted::Cache::Entry::Entry,
) -> Option<Record> {
	if Envelope.Namespace != NAMESPACE || Envelope.Producer != FORMAT {
		return None;
	}

	let Record: Record =
		serde_json::from_value(Envelope.Payload.clone()).ok()?;

	if !Hosted::Digest::Is_Canonical::Fn(&Record.Key)
		|| Record.Key != Envelope.Source
		|| Record.Outputs.is_empty()
	{
		return None;
	}

	{
		let mut Seen: bbtree::unsync::BBTreeSet<(u8, &str)> =
			bbtree::unsync::BBTreeSet::new();

		for Each in &Record.Outputs {
			let Kind = match Each.Place {
				Place::Generated => 0u8,

				Place::Expanded => 1u8,
			};

			if !Valid_Name(&Each.Name)
				|| !Hosted::Digest::Is_Canonical::Fn(&Each.Digest)
				|| !Seen.insert((Kind, Each.Name.as_str()))
			{
				return None;
			}
		}
	}

	Some(Record)
}

/// Enforce record age, count and referenced-object byte limits through the
/// shared `Hosted::Cache::Collect::Run` policy and sweep unreferenced objects
/// and stale temp files; the just-recorded stage is protected.
fn Collect(
	Context: &Context,

	Manager: &Hosted::Cache::Manager::Manager,

	Keep: &Hosted::Cache::Key::Key,
) {
	let Dir = Context.Dir.clone();

	let Content = |Entries: &[Hosted::Cache::Entry::Entry]| {
		let mut Objects = bbtree::unsync::BBTreeSet::new();

		let mut Bytes = 0u64;

		for Envelope in Entries {
			let Some(Record) = Decode_Record(Envelope) else {
				continue;
			};

			for Output in &Record.Outputs {
				if !Hosted::Digest::Is_Canonical::Fn(&Output.Digest) {
					continue;
				}

				if Objects.insert(Output.Digest.clone()) {
					Bytes = Bytes.saturating_add(
						Hosted::Cache::Object::Path(&Dir, &Output.Digest)
							.and_then(|At| std::fs::metadata(At).ok())
							.filter(|Meta| Meta.is_file())
							.map(|Meta| Meta.len())
							.unwrap_or(0),
					);
				}
			}
		}

		Hosted::Cache::Collect::Content { Objects, Bytes, ..Default::default() }
	};

	let Content_Ref: &dyn Fn(
		&[Hosted::Cache::Entry::Entry],
	) -> Hosted::Cache::Collect::Content = &Content;

	let Report = Hosted::Cache::Collect::Run(
		Manager,
		Hosted::Cache::Collect::Options {
			Label: Hosted::Cache::Layout::Kind::Registry.Directory(),

			Keep: Some(Keep),

			Dead: None,

			Content: Content_Ref,

			Sweep_Objects: true,

			Sweep_Trees: false,
		},
	);

	Hosted::Cache::Metrics::Shared().Pruned(
		Report.Evicted,
		Report.Temps_Removed,
		Report.Objects_Removed,
	);
}

/// Resolve one output slot under the stage's output directories.
fn Destination(Context: &Context, Place: Place, Name: &str) -> Option<PathBuf> {
	if !Valid_Name(Name) {
		return None;
	}

	Some(match Place {
		Place::Generated => Context.Generated.join(Name),

		Place::Expanded => Context.Expanded.join(Name),
	})
}

/// Whether `At` has exactly the recorded size and SHA-256.
fn Matches(At: &Path, Expected: &Output) -> bool {
	match Hosted::Digest::Stream::Read(At) {
		Ok((Digest, Size)) => {
			Size == Expected.Size && Digest == Expected.Digest
		},

		Err(_) => false,
	}
}

/// Try to satisfy the stage from a record: verify every output, repair missing
/// or differing ones from verified objects, then replay the recorded
/// directives. Returns `(answer, repaired_count)`; `None` means fall back to
/// `Execute`.
fn Try_Hit(
	Context: &Context,

	Record: &Record,

	Slots: &[(Place, String)],

	Directives: &mut Build,
) -> Option<(usize, usize)> {
	if Record.Outputs.len() != Slots.len() {
		return None;
	}

	for (Each, (Place, Name)) in Record.Outputs.iter().zip(Slots) {
		if Each.Place != *Place || Each.Name != *Name {
			return None;
		}
	}

	let mut Repair: Vec<(PathBuf, Vec<u8>)> = Vec::new();

	for Each in &Record.Outputs {
		let At = Destination(Context, Each.Place, &Each.Name)?;

		if Matches(&At, Each) {
			continue;
		}

		let Bytes = Hosted::Cache::Object::Read(&Context.Dir, &Each.Digest)?;

		if Bytes.len() as u64 != Each.Size {
			return None;
		}

		Repair.push((At, Bytes));
	}

	for (At, Bytes) in &Repair {
		Hosted::File::Writes::WriteAtomicBytes::Fn(At, Bytes).ok()?;
	}

	for Each in &Record.Rerun {
		Directives.Watch_Existing(Each);
	}

	for Each in &Record.Warnings {
		Directives.Warn(Each);
	}

	Some((Record.Result, Repair.len()))
}

/// Directives one stage added: only `rerun-if-changed` and `warning` are
/// cacheable; any other change refuses the record.
struct Delta {
	Rerun: Vec<String>,

	Warnings: Vec<String>,
}

/// Compute what `After` added to `Before`; `None` when a non-replayable
/// directive kind changed.
fn Delta_Of(Before: &Build, After: &Build) -> Option<Delta> {
	if Before.Env_Watch != After.Env_Watch
		|| Before.Env != After.Env
		|| Before.Cfg != After.Cfg
		|| Before.Check != After.Check
	{
		return None;
	}

	Some(Delta {
		Rerun: After
			.Rerun
			.iter()
			.filter(|Each| !Before.Rerun.contains(Each))
			.cloned()
			.collect(),
		Warnings: After
			.Warning
			.iter()
			.filter(|Each| !Before.Warning.contains(Each))
			.cloned()
			.collect(),
	})
}

/// Record a successful miss: store every output as a content-addressed object
/// and write the stage record through the shared manager. Returns `false` when
/// an output cannot be read or stored (no record is written; the next run is a
/// miss).
fn Capture(
	Context: &Context,

	Manager: &Hosted::Cache::Manager::Manager,

	Manager_Key: &Hosted::Cache::Key::Key,

	Key: &str,

	Slots: &[(Place, String)],

	Answer: usize,

	Delta: &Delta,
) -> bool {
	let mut Outputs = Vec::with_capacity(Slots.len());

	for (Place, Name) in Slots {
		let Some(At) = Destination(Context, *Place, Name) else {
			return false;
		};

		let Ok((Digest, Size)) = Hosted::Digest::Stream::Read(&At) else {
			return false;
		};

		if !Hosted::Cache::Object::Store_Path(&Context.Dir, &Digest, &At) {
			return false;
		}

		Outputs.push(Output {
			Place: *Place,
			Name: Name.clone(),
			Size,
			Digest,
		});
	}

	Manager
		.Write(
			Manager_Key,
			&Record {
				Key: Key.to_string(),

				Result: Answer,

				Rerun: Delta.Rerun.clone(),

				Warnings: Delta.Warnings.clone(),

				Outputs,
			},
		)
		.is_ok()
}

/// Whether `Name` is a single safe file name (no traversal or separators).
fn Valid_Name(Name: &str) -> bool {
	if Name.is_empty() || Name == "." || Name == ".." {
		return false;
	}

	!Name.chars().any(|Each| {
		matches!(Each, '/' | '\\' | ':' | '\t' | '\n' | '\r' | '\0')
	})
}

use std::{
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Compositional::Build::Build::BuildBuild as Build;

#[cfg(test)]
mod Tests {
	include!("Reactor/Tests.rs");
}
