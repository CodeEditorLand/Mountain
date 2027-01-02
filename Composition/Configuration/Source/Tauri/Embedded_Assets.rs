//! # MountainComposition::Tauri::Embedded_Assets: prune, validate and manifest the embedded frontend
//!
//! ## Contract
//!
//! - `Fn(<Base>) -> Result<(), Box<dyn Error>>`: after `Target/frontend` is
//!   materialized, computes the exact destination set the current source trees
//!   produce (`Sky/Target` minus `Static`, the Rest tree's
//!   `Static/Application/*`, `Static/node_modules*`, `Static/extensions*` and
//!   the Worker runtime), then:
//!   1. refuses a case-folded duplicate destination (two source files that
//!      would collide in the embedded asset map),
//!   2. removes every file in `Target/frontend` that no current source produces
//!      - stale/unreferenced assets left by an earlier build - and removes the
//!      directories that become empty,
//!   3. refuses a missing expected destination (a source file that did not land
//!      in the embedded tree),
//!   4. warns, without failing, for every required embedded destination the
//!      compiled-in `Host_Entry` facts declare for host `Tauri-Embed` with mode
//!      `Embed` that has no node in the tree (`Required`/`Missing_Required`),
//!   5. writes `Target/asset-manifest.json` - the `land.rest.asset-graph.v1`
//!      graph of the pruned tree with kind, bare MIME type, embedded route and
//!      byte length for every file and the SHA-256 of the small hot shell
//!      document set (`Hot`: documents, NLS, product and worker entries by
//!      classification, plus the three Rest workbench boot entries), written
//!      only when its bytes changed.
//!   6. consumes that graph into the one typed `land.rest.resource-table.v1`
//!      table (`Target/resource-table.json`, source -> variant -> destination)
//!      and renders its hot resources into generated Rust constants
//!      (`Target/resource-constants.rs`, `include_bytes!`/`include_str!`).
//! - `Run(<Base>) -> Result<Summary, Box<dyn Error>>`: the same stages
//!   returning `Summary { Expected, Pruned, Missing_Required, Nodes,
//!   Total_Bytes }`; `Fn` delegates to it, so the synchronous materializer and
//!   the opt-in `Asset_Proactor` embed stage share one implementation.
//! - `MUST` skip silently when `Target/frontend` is not a directory or no
//!   source produces any destination (a non-embedded or pre-frontend build).
//! - `MUST` skip when the typed `KnowledgeDCE` host decision
//!   (`Build::Resolution::Host::Resolve::Host_And_Embedded_Of_Process`) is
//!   `Tauri-Server`: that host loads the workbench from its server URL and
//!   embeds no frontend, so a stale `Target/frontend` left by an earlier Tauri
//!   build is neither pruned, validated nor manifested for it.
//! - `MUST NOT` re-hash the whole tree: the 1.6 GB embedded frontend is
//!   validated by metadata (path, kind, length), matching
//!   `Build::Transaction::Frontend::Outputs`; only `Hot` paths are read.
//!
//! ## Limits
//!
//! - Expected destinations are derived by `Expected_Set` from the shared
//!   `Materialize_Static_Application_At::Sources` plan, which reads
//!   `Common::Bundle::ResourceTable::Collect::Frontend_Sources`; no separate
//!   hand copy-source or Expected_Set path list exists.
//! - A required embedded destination absent from the tree is a warning, not an
//!   error: the producer (Sky/Rest/Worker build) owns its presence, and
//!   non-workbench hosts legitimately omit it. The requirement list itself is
//!   the generated `HostEntries` facts, not a hand-maintained key list.
//! - The manifest is a build-time validation artifact under `Target/`; it is
//!   not embedded (it sits beside `Target/frontend`, not inside it) and no
//!   runtime code reads it.
//! - Pruning removes only files; directories that still hold a file stay.

/// Counts observed while pruning, validating and manifesting the embedded
/// tree. Returned by `Run` to the synchronous materializer's caller and to
/// the opt-in `Asset_Proactor` job report; `Fn` discards it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
	/// Expected destination count produced by the current sources.
	pub Expected: usize,

	/// Stale files removed from the target tree.
	pub Pruned: usize,

	/// Required embedded destinations absent from the graph (warnings, not
	/// failures).
	pub Missing_Required: usize,

	/// Nodes in the written asset graph.
	pub Nodes: usize,

	/// Total bytes of the graph nodes.
	pub Total_Bytes: u64,
}

/// Prune, validate and manifest `Base/Target/frontend`.
pub(crate) fn Fn(
	Base: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	Run(Base).map(|_Summary| ())
}

/// Prune, validate and manifest `Base/Target/frontend`, returning the counts
/// observed. This is the one implementation shared by `Fn` (the synchronous
/// materializer) and `Asset_Proactor`'s embed stage.
pub(crate) fn Run(
	Base: &std::path::Path,
) -> Result<Summary, Box<dyn std::error::Error>> {
	// The host adapter is the typed `KnowledgeDCE` machine's decision, not a
	// hand test here: `Tauri-Server` (Product=Server) embeds nothing.
	let (Host, _EmbeddedAssets) =
		Common::Domain::Route::Host::Resolve_Of_Process();

	if Host == "Tauri-Server" {
		return Ok(Summary::default());
	}

	let Target = Base.join("Target/frontend");

	if !Target.is_dir() {
		return Ok(Summary::default());
	}

	let Expected = Expected_Set(Base);

	if Expected.is_empty() {
		return Ok(Summary::default());
	}

	// 1. Duplicate destinations (ASCII case-folded, like the embedded map).
	let mut Folded: BBTreeMap<String, String> = BBTreeMap::new();

	for Path in &Expected {
		if let Some(Previous) =
			Folded.insert(Path.to_ascii_lowercase(), Path.clone())
		{
			return Err(format!(
				"embedded frontend: duplicate destination `{Path}` collides \
				 with `{Previous}`"
			)
			.into());
		}
	}

	// 2. Prune stale/unreferenced files, then the directories left empty.
	let mut Present: Vec<String> = Vec::new();

	let mut Dirs: Vec<std::path::PathBuf> = Vec::new();

	Walk_Target(&Target, &Target, &mut Present, &mut Dirs);

	let Stale: Vec<String> =
		Present.into_iter().filter(|Path| !Expected.contains(Path)).collect();

	for Path in &Stale {
		let _ = std::fs::remove_file(Target.join(Path.as_str()));
	}

	Dirs.sort_by(|Left, Right| {
		Right.components().count().cmp(&Left.components().count())
	});

	for Dir in &Dirs {
		let _ = std::fs::remove_dir(Dir);
	}

	if !Stale.is_empty() {
		Note(&format!(
			"embedded frontend: pruned {} stale asset(s) from Target/frontend \
			 (e.g. {})",
			Stale.len(),
			Stale.iter().take(5).cloned().collect::<Vec<_>>().join(", ")
		));
	}

	// 3. Every expected destination must exist after materialization.
	let Missing: Vec<&String> = Expected
		.iter()
		.filter(|Path| !Target.join(Path.as_str()).is_file())
		.collect();

	if !Missing.is_empty() {
		return Err(format!(
			"embedded frontend: {} expected asset(s) missing from \
			 Target/frontend (e.g. {})",
			Missing.len(),
			Missing
				.iter()
				.take(5)
				.map(|Path| Path.as_str())
				.collect::<Vec<_>>()
				.join(", ")
		)
		.into());
	}

	// 4. Build, validate and emit the static asset manifest.
	let Graph = Common::Bundle::AssetGraph::Collect::Fn(&Target, Hot)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Common::Bundle::AssetGraph::Validate::Fn(&Graph, &[])
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Missing_Required = Missing_Required(&Graph);

	if !Missing_Required.is_empty() {
		Note(&format!(
			"embedded frontend is missing runtime entr{}: {}",
			if Missing_Required.len() == 1 { "y" } else { "ies" },
			Missing_Required.join(", ")
		));
	}

	Common::Bundle::AssetGraph::Write::Fn(
		&Base.join("Target/asset-manifest.json"),
		&Graph,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// The one typed resource table: the graph becomes source -> variant ->
	// destination rows, validated and written beside the manifest, and its
	// hot resources (documents, NLS bundles, product manifests, codicons,
	// fonts, themes and webview assets) become generated Rust
	// `include_bytes!`/`include_str!` constants.
	let Resource_Table = Common::Bundle::ResourceTable::Collect::From_Graph(
		&Graph,
		"Tauri-Embed",
	);

	Common::Bundle::ResourceTable::Validate::Fn(&Resource_Table)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Common::Bundle::ResourceTable::Write::Fn(
		&Base.join("Target/resource-table.json"),
		&Resource_Table,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Common::Bundle::ResourceTable::Materialize::Rust(
		&Common::Bundle::ResourceTable::Collect::Include_From_Graph(
			&Graph,
			"Tauri-Embed",
			"Target/frontend",
		),
		&Base.join("Target/resource-constants.rs"),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(Summary {
		Expected: Expected.len(),

		Pruned: Stale.len(),

		Missing_Required: Missing_Required.len(),

		Nodes: Graph.Nodes.len(),

		Total_Bytes: Graph.TotalBytes,
	})
}

/// The exact destination set the current source trees produce.
///
/// Reads the same `Sources` plan `Materialize_Static_Application_At` copies,
/// so a new embedded source cannot be materialized without also being pruned
/// and validated here.
fn Expected_Set(Base: &std::path::Path) -> BBTreeSet<String> {
	let mut Expected = BBTreeSet::new();

	for (Source, Prefix) in
		crate::Tauri::Materialize_Static_Application_At::Sources(Base)
	{
		Add(&mut Expected, &Source, &Prefix);
	}

	Expected
}

/// Add the destination(s) one source path maps to under `Prefix`.
fn Add(
	Expected: &mut BBTreeSet<String>,

	Source: &std::path::Path,

	Prefix: &str,
) {
	let Ok(Meta) = std::fs::symlink_metadata(Source) else {
		return;
	};

	let Prefix = Spatial::Path::Slash::Fn(Prefix);

	if Meta.is_dir() {
		Walk_Source(Expected, Source, &Prefix);
	} else {
		Expected.insert(Prefix);
	}
}

/// Add every file under `Dir` as `Prefix/<relative>`.
fn Walk_Source(
	Expected: &mut BBTreeSet<String>,

	Dir: &std::path::Path,

	Prefix: &str,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(Meta) = std::fs::symlink_metadata(&Path) else {
			continue;
		};

		let Child = format!("{Prefix}/{}", Entry.file_name().to_string_lossy());

		if Meta.is_dir() {
			Walk_Source(Expected, &Path, &Child);
		} else {
			Expected.insert(Child);
		}
	}
}

/// Collect every file's root-relative path and every non-root directory.
fn Walk_Target(
	Root: &std::path::Path,

	Dir: &std::path::Path,

	Files: &mut Vec<String>,

	Dirs: &mut Vec<std::path::PathBuf>,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(Meta) = std::fs::symlink_metadata(&Path) else {
			continue;
		};

		if Meta.is_dir() {
			if Path != Root {
				Dirs.push(Path.clone());
			}

			Walk_Target(Root, &Path, Files, Dirs);
		} else if let Ok(Relative) = Path.strip_prefix(Root) {
			Files.push(Spatial::Path::Slash::Fn(&Relative.to_string_lossy()));
		}
	}
}

/// Facts-derived required embedded entries: every typed resource-table row
/// for the embedded Tauri host whose mode is `embed`, as destination paths
/// relative to `Target/frontend`. The rows come from the compiled-in
/// `HostEntries` facts through the one `Common::Bundle::ResourceTable` owner
/// (the same table `Build::Resolution::Host::Resolve` reads), not a hand list.
fn Required() -> Vec<String> {
	let mut Required: Vec<String> =
		Common::Bundle::ResourceTable::Collect::From_Host("Tauri-Embed")
			.Rows
			.into_iter()
			.filter(|Row| {
				Row.Mode == Common::Bundle::ResourceTable::Model::Mode::Embed
			})
			.map(|Row| {
				Spatial::Path::Slash::Fn(&Row.Destination)
					.trim_start_matches('/')
					.trim_end_matches('/')
					.to_string()
			})
			.filter(|To| !To.is_empty())
			.collect();

	Required.sort();

	Required.dedup();

	Required
}

/// Required destinations absent from the graph (a directory row is satisfied
/// by any node under `<To>/`).
fn Missing_Required(
	Graph: &Common::Bundle::AssetGraph::Model::Graph,
) -> Vec<String> {
	Required()
		.into_iter()
		.filter(|To| {
			!Graph.Nodes.iter().any(|Node| {
				if Node.Path.eq_ignore_ascii_case(To) {
					return true;
				}

				match Node.Path.get(..To.len()) {
					Some(Prefix) if Prefix.eq_ignore_ascii_case(To) => {
						Node.Path.as_bytes().get(To.len()) == Some(&b'/')
					},

					_ => false,
				}
			})
		})
		.collect()
}

/// Whether a relative path's content SHA-256 is recorded in the embedded asset
/// manifest: every document, NLS script/data file, product manifest and worker
/// entry (classification-driven), plus the three workbench boot entries Rest
/// declares in `Bundle::Workbench::Entries`.
fn Hot(Relative: &str) -> bool {
	Common::Bundle::ResourceTable::Classify::Hot(Relative)
}

/// Report one build-time note as a Cargo warning inside a build script and on
/// stderr otherwise.
fn Note(Message: &str) {
	if Hosted::Environment::Read::OS("CARGO").is_some() {
		println!("cargo:warning={Message}");
	} else {
		eprintln!("[land-asset-graph] {Message}");
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
