//! # Build::Reactor: incremental typed lane for the script-transpile phase
//!
//! ## Contract
//!
//! - `Fn(Source, Target) -> Result<(), Box<dyn Error>>`: discover every
//!   `.ts`/`.cts` unit under `Source`, digest each unit from its bytes, the
//!   extension, the format version and the transpiler source, and compare it
//!   with the manifest under `Target/land-build-reactor/manifest.tsv`.
//! - Fresh units (same unit digest and an output whose bytes still hash to the
//!   recorded output digest) are skipped. Stale units run on a bounded worker
//!   lane (`available_parallelism` clamped to `1..=16`), and their outputs are
//!   written atomically only when the bytes differ.
//! - `MUST` emit `cargo:rerun-if-changed` for every discovered source, sorted
//!   by relative path, whether fresh or stale.
//! - `MUST` remove outputs tracked by the previous manifest whose source is
//!   gone, and drop them from the new manifest.
//! - `MUST` leave outputs and the manifest untouched when any unit fails.
//! - `LAND_BUILD_TRACE=1` prints one timing summary line to stderr.
//!
//! ## Limits
//!
//! - Owns only the script-transpile phase; Maintain's pipeline is unchanged.
//! - Freshness is byte-exact: a skipped unit is never transpiled, so the digest
//!   must cover everything `Transpile::Source` reads (source bytes, extension,
//!   transpiler source, OXC options in that source).

/// Run the incremental script-transpile lane.
pub(super) fn Fn(
	Source:&Path,

	Target:&Path,
) -> Result<(), Box<dyn std::error::Error>> {

	let Started = std::time::Instant::now();

	let Manifest_At = Manifest::Path(Target);

	let Units = Discover(Source, Target)?;

	let Previous = Manifest::Read(&Manifest_At, Target);

	let mut Stale:Vec<usize> = Vec::new();

	for (Index, Each) in Units.iter().enumerate() {
		println!("cargo:rerun-if-changed={}", Each.Path.display());

		if let Some(Entry) = Previous.get(&Each.Rel) {
			if Entry.Unit == Each.Digest {
				if let Ok(Bytes) = std::fs::read(&Each.Out) {
					if Digest::Hex(&Bytes) == Entry.Output {
						continue;
					}
				}
			}
		}

		Stale.push(Index);
	}

	let Workers = std::thread::available_parallelism()
		.map(|Each| Each.get())
		.unwrap_or(1)
		.clamp(1, 16)
		.min(Stale.len().max(1));

	let Transpile_Started = std::time::Instant::now();

	let Outputs = Lane::Fn(&Units, &Stale, Workers)?;

	let Transpile_Elapsed = Transpile_Started.elapsed();

	let Write_Started = std::time::Instant::now();

	let mut Next:BTreeMap<String, Manifest::Entry> = BTreeMap::new();

	let mut Written = 0usize;

	for (Index, Each) in Units.iter().enumerate() {
		let Output_Digest =
			match Outputs.get(Index).and_then(|Each| Each.as_deref()) {
				Some(Text) => {
					if Output::Write_If_Changed(&Each.Out, Text.as_bytes())? {
						Written += 1;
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

			Manifest::Entry { Unit:Each.Digest.clone(), Output:Output_Digest },
		);
	}

	let mut Removed = 0usize;

	// A rename that keeps the `.js` path (e.g. `C.ts` -> `C.cts`) leaves a
	// stale manifest key pointing at an output the current units still
	// produce. Never remove a path that is still produced.
	let Produced:BTreeSet<PathBuf> =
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

	Manifest::Write(&Manifest_At, &Next)?;

	let Write_Elapsed = Write_Started.elapsed();

	if std::env::var("LAND_BUILD_TRACE").ok().as_deref() == Some("1") {
		eprintln!(
			"land-build-reactor: units={} fresh={} transpiled={} written={} removed={} workers={} transpile_ms={} write_ms={} total_ms={}",

			Units.len(),

			Units.len() - Stale.len(),

			Stale.len(),

			Written,

			Removed,

			Workers,

			Transpile_Elapsed.as_millis(),

			Write_Elapsed.as_millis(),

			Started.elapsed().as_millis(),
		);
	}

	Ok(())
}

/// One discovered script unit with its relative path, source bytes and
/// content digest.
struct Unit {

	Rel:String,

	Path:PathBuf,

	Out:PathBuf,

	Text:String,

	Digest:String,
}

/// Discover every `.ts`/`.cts` under `Root`, read it once, digest it and sort
/// units by their forward-slash relative path.
fn Discover(
	Root:&Path,

	Target:&Path,
) -> Result<Vec<Unit>, Box<dyn std::error::Error>> {

	let mut Paths = Vec::new();

	Collect(Root, &mut Paths)?;

	let mut Units = Vec::with_capacity(Paths.len());

	for Path in Paths {
		let Relative = Path.strip_prefix(Root)?;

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

		let Text = std::fs::read_to_string(&Path)?;

		let Digest = Digest::Unit(&Extension, Text.as_bytes());

		Units.push(Unit {
			Rel,

			Out:Target.join(Relative).with_extension("js"),

			Path,

			Text,

			Digest,
		});
	}

	Units.sort_by(|A, B| A.Rel.cmp(&B.Rel));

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

/// Collect `.ts`/`.cts` files under `Dir`, descending into subdirectories.
fn Collect(Dir:&Path, Into:&mut Vec<PathBuf>) -> std::io::Result<()> {

	for Each in std::fs::read_dir(Dir)? {
		let Each = Each?;

		let Path = Each.path();

		if Path.is_dir() {
			Collect(&Path, Into)?;

			continue;
		}

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		if Extension == Some("ts") || Extension == Some("cts") {
			Into.push(Path);
		}
	}

	Ok(())
}

#[path = "Reactor/Digest.rs"]
mod Digest;

#[path = "Reactor/Lane.rs"]
mod Lane;

#[path = "Reactor/Manifest.rs"]
mod Manifest;

#[path = "Reactor/Output.rs"]
mod Output;

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
