//! # Build::Reactor: incremental typed lane for the script-transpile phase
//!
//! ## Contract
//!
//! - `Fn(Source, Target) -> Result<(), Box<dyn Error>>`: take the one script
//!   tree from `Build::Discover` (shared with the default `Walk` lane), digest
//!   each `.ts`/`.cts` unit from its bytes, the extension, the format version
//!   and the transpiler source, and compare it with the
//!   `Hosted::Cache::Manager` records under the shared
//!   `Hosted::Cache::Layout::Directory(Target, Kind::Mountain_Script)` root
//!   (`<main-workspace>/Target/build-reactor/land-build-reactor`; namespace
//!   `mountain-script`, one entry per relative script path).
//! - Fresh units (same unit digest and an output whose bytes still hash to the
//!   recorded output digest) are skipped. Stale units run on a bounded worker
//!   lane (`available_parallelism` clamped to `1..=16`), and their outputs are
//!   written atomically only when the bytes differ.
//! - `MUST` emit one `cargo:rerun-if-changed` for the script-tree root
//!   directory whether units are fresh or stale (mechanism: `Discover::Watch`);
//!   Cargo's recursive directory watch covers added, removed and modified
//!   `.ts`/`.cts` sources anywhere under the root.
//! - `MUST` remove outputs tracked by the previous manifest whose source is
//!   gone, and drop them from the new manifest.
//! - `MUST` leave outputs and the manifest untouched when any unit fails.
//! - `LAND_BUILD_TRACE=1` prints one timing summary line to stderr, including
//!   the shared `Hosted::Cache::Metrics` hit/miss/write/pruned counters.
//!
//! ## Limits
//!
//! - Owns only the script-transpile phase; Maintain's pipeline is unchanged.
//! - Freshness is byte-exact: a skipped unit is never transpiled, so the digest
//!   must cover everything `Transpile::Source` reads (source bytes, extension,
//!   transpiler source, OXC options in that source).

/// Run the incremental script-transpile lane.
pub(super) fn Fn(
	Source: &Path,

	Target: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Started = Clock.Uptime();

	let Manifest_Root = Manifest::Root(Target);

	let Tree = super::Discover::Fn(Source)?;

	super::Discover::Watch(&Tree);

	let Units = Discover(&Tree, Target)?;

	let Previous = Manifest::Read(&Manifest_Root, Target);

	let Counters = Hosted::Cache::Metrics::Counters::default();

	let mut Stale: Vec<usize> = Vec::new();

	for (Index, Each) in Units.iter().enumerate() {
		if let Some(Entry) = Previous.get(&Each.Rel) {
			if Entry.Unit == Each.Digest {
				if let Ok(Bytes) = std::fs::read(&Each.Out) {
					if Digest::Hex(&Bytes) == Entry.Output {
						Counters.Hit();

						continue;
					}
				}
			}
		}

		Counters.Miss();

		Stale.push(Index);
	}

	let Workers = std::thread::available_parallelism()
		.map(|Each| Each.get())
		.unwrap_or(1)
		.clamp(1, 16)
		.min(Stale.len().max(1));

	let Transpile_Started = Clock.Uptime();

	let Outputs = Lane::Fn(&Units, &Stale, Workers)?;

	let Transpile_Elapsed = Clock.Uptime().saturating_sub(Transpile_Started);

	let Write_Started = Clock.Uptime();

	let mut Next: BBTreeMap<String, Manifest::Entry> = BBTreeMap::new();

	let mut Written = 0usize;

	for (Index, Each) in Units.iter().enumerate() {
		let Output_Digest =
			match Outputs.get(Index).and_then(|Each| Each.as_deref()) {
				Some(Text) => {
					if Output::Write_If_Changed(&Each.Out, Text.as_bytes())? {
						Written += 1;

						Counters.Write();
					}

					Digest::Hex(Text.as_bytes())
				},

				None => {
					Previous
						.get(&Each.Rel)
						.map(|Each| Each.Output.clone())
						.ok_or_else(|| {
							format!(
								"reactor lost the fresh output for {}",
								Each.Rel
							)
						})?
				},
			};

		Next.insert(
			Each.Rel.clone(),
			Manifest::Entry {
				Unit: Each.Digest.clone(),
				Output: Output_Digest,
			},
		);
	}

	let mut Removed = 0usize;

	// A rename that keeps the `.js` path (e.g. `C.ts` -> `C.cts`) leaves a
	// stale manifest key pointing at an output the current units still
	// produce. Never remove a path that is still produced.
	let Produced: BBTreeSet<PathBuf> =
		Units.iter().map(|Each| Each.Out.clone()).collect();

	for Rel in Previous.keys() {
		if Next.contains_key(Rel) {
			continue;
		}

		if let Some(Out) = Manifest::Output_Path(Rel, Target) {
			if Produced.contains(&Out) {
				continue;
			}

			match std::fs::remove_file(&Out) {
				Ok(()) => Removed += 1,

				Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {},

				Err(Why) => return Err(Why.into()),
			}
		}
	}

	Manifest::Write(&Manifest_Root, &Next)?;

	let Write_Elapsed = Clock.Uptime().saturating_sub(Write_Started);

	Counters.Pruned(Removed as u64, 0, 0);

	if Hosted::Environment::Read::String("LAND_BUILD_TRACE").as_deref()
		== Some("1")
	{
		let Totals = Counters.Snapshot();

		Hosted::BestEffort_Stderr!(
			"land-build-reactor: units={} fresh={} transpiled={} written={} removed={} workers={} transpile_ms={} write_ms={} total_ms={} cache_hits={} cache_misses={} cache_writes={} cache_pruned={}",
			Units.len(),
			Units.len() - Stale.len(),
			Stale.len(),
			Written,
			Removed,
			Workers,
			Transpile_Elapsed.as_millis(),
			Write_Elapsed.as_millis(),
			Clock.Uptime().saturating_sub(Started).as_millis(),
			Totals.Hits,
			Totals.Misses,
			Totals.Writes,
			Totals.Pruned,
		);
	}

	Ok(())
}

/// One discovered script unit with its relative path, source bytes and
/// content digest.
struct Unit {
	Rel: String,

	Path: PathBuf,

	Out: PathBuf,

	Text: String,

	Digest: String,
}

/// Build one unit per discovered script, reading each source once and
/// digesting it; the shared `Build::Discover` tree already sorted the files by
/// their forward-slash relative path.
fn Discover(
	Tree: &super::Discover::Tree,

	Target: &Path,
) -> Result<Vec<Unit>, Box<dyn std::error::Error>> {
	let mut Units = Vec::with_capacity(Tree.Files.len());

	for Each in &Tree.Files {
		let Path = &Each.Path;

		let Relative = &Each.Relative;

		let Rel = Relative
			.components()
			.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
			.collect::<Vec<_>>()
			.join("/");

		let Extension = Path
			.extension()
			.and_then(|Each| Each.to_str())
			.unwrap_or("")
			.to_string();

		let Text = std::fs::read_to_string(Path)?;

		let Digest = Digest::Unit(&Extension, Text.as_bytes());

		Units.push(Unit {
			Rel,

			Out: Target.join(Relative).with_extension("js"),

			Path: Path.clone(),

			Text,

			Digest,
		});
	}

	// Two sources that differ only in extension (`.ts`/`.cts`) map to the same
	// `.js` output. Refuse the ambiguity instead of letting write order pick a
	// winner.
	for Pair in Units.windows(2) {
		if Pair[0].Out == Pair[1].Out {
			return Err(format!(
				"script reactor: {} and {} both emit {}",
				Pair[0].Rel,
				Pair[1].Rel,
				Pair[1].Out.display()
			)
			.into());
		}
	}

	Ok(Units)
}

#[path = "Reactor/Digest.rs"]
mod Digest;

#[path = "Reactor/Lane.rs"]
mod Lane;

#[path = "Reactor/Manifest.rs"]
mod Manifest;

#[path = "Reactor/Output.rs"]
mod Output;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
