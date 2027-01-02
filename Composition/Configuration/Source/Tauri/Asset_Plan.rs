//! # MountainComposition::Tauri::Asset_Plan: the pure materialization plan and per-file copy primitives
//!
//! ## Contract
//!
//! - `Plan::Of(<Base>) -> Result<Plan, String>`: the one read-only planning
//!   step shared by the synchronous `Materialize_Static_Application_At::Fn` and
//!   the opt-in `Asset_Proactor`. It applies the typed host gate
//!   (`Tauri-Server` embeds nothing and skips), the `Sky/Target` presence gate
//!   (missing skips) and the Rest `out/vs` refusal, then expands the single
//!   `Sources(<Base>)` list into one `File { Source, Destination, Bytes }` row
//!   per source file, sorted by destination (deterministic, independent of
//!   filesystem enumeration order). It never creates, writes or removes
//!   anything.
//! - `Copy_File(<Source>, <Dest>, <Root>) -> io::Result<Copy_Outcome>`: copies
//!   one source file to `Dest` as a real file (never a symlink). It creates the
//!   destination parents below `Root` (replacing a stale file or symlink
//!   component where a directory is needed), replaces a stale destination
//!   directory or symlink, skips an unchanged regular destination (same size
//!   and modified time) so its mtime is preserved, and otherwise writes through
//!   a unique sibling temporary file (copy, then explicit source mtime) renamed
//!   over the destination - removing an existing target once and retrying where
//!   the OS refuses rename-over-existing, exactly like
//!   `Hosted::File::Writes::WriteAtomic`. A failed copy removes its temporary file.
//! - `Ensure_Directory(<Root>, <Dir>) -> io::Result<()>`: creates `Dir` and its
//!   missing parents, replacing a stale non-directory strictly below `Root`
//!   along the way.
//!
//! ## Limits
//!
//! - The plan is metadata only: a source that disappears or changes between
//!   planning and copying surfaces as a typed per-file copy failure.
//! - A source symlink is treated as its target file (its content is copied); a
//!   directory symlink inside a source tree is not followed (it is not
//!   `is_dir()` under `symlink_metadata` and is copied as a leaf, which fails
//!   if it points to a directory), matching `Embedded_Assets::Add`.
//! - Only exact duplicate destinations are refused while planning; ASCII
//!   case-folded duplicates are refused by `Embedded_Assets` after the copy, as
//!   before.
//! - Atomicity is per file: a sibling temporary plus rename, no fsync of the
//!   file or its parent directory, and a failed replace after removing the
//!   target can leave the destination absent until the next run.

use std::{
	io,
	path::{Component, Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};

/// Relative directory (under `Base`) the embedded frontend is materialized
/// to.
pub const Target_Relative: &str = "Target/frontend";

/// One source file materialized to one destination under the frontend target.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct File {
	/// Source file path (under the canonicalized source root).
	pub Source: PathBuf,

	/// Slash-normalized destination relative to `Base/Target/frontend`.
	pub Destination: String,

	/// Source byte length observed while planning.
	pub Bytes: u64,
}

/// The read-only result of planning one materialization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
	/// The host embeds no frontend or `Sky/Target` is absent; the caller
	/// does nothing.
	Skipped(Skip),

	/// The plan to materialize.
	Ready(Ready),
}

/// Why planning produced no work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skip {
	/// The typed host decision is `Tauri-Server`; it embeds nothing.
	Server_Host,

	/// `Sky/Target` is not a directory; there is no frontend to materialize.
	No_Sky_Target,
}

/// A ready materialization plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ready {
	/// `Element/Mountain`-style base directory the plan was built from.
	pub Base: PathBuf,

	/// `Base/Target/frontend`.
	pub Target: PathBuf,

	/// Every file to materialize, sorted by `Destination`.
	pub Files: Vec<File>,

	/// Sum of `Files[..].Bytes`.
	pub Total_Bytes: u64,

	/// Number of distinct source roots from `Sources`.
	pub Roots: usize,
}

/// How one file copy settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copy_Outcome {
	/// The destination was written from the source.
	Copied {
		/// Source byte length.
		Bytes: u64,
	},

	/// The destination already had the same size and modified time; it was
	/// left untouched.
	Skipped {
		/// Source byte length.
		Bytes: u64,
	},
}

impl Plan {
	/// Plan one materialization from `Base` without writing anything.
	///
	/// # Errors
	///
	/// Returns a refusal naming the Rest tree when `out/vs` is missing, or
	/// the failing path when a source root cannot be canonicalized, read or
	/// stat, or when two sources map to the same exact destination.
	pub fn Of(Base: &Path) -> Result<Plan, String> {
		// Only a host that embeds the frontend gets the private
		// `Target/frontend` copy. `Tauri-Server` embeds nothing.
		let (Host, _EmbeddedAssets) =
			Common::Domain::Route::Host::Resolve_Of_Process();

		if Host == "Tauri-Server" {
			return Ok(Plan::Skipped(Skip::Server_Host));
		}

		if !Base.join("../Sky/Target").is_dir() {
			return Ok(Plan::Skipped(Skip::No_Sky_Target));
		}

		let Rest = Base.join("../Rest/Target/Microsoft/VSCode");

		let Vs = Rest.join("out/vs");

		if !Vs.is_dir() {
			return Err(format!(
				"Static/Application: Rest tree incomplete at {}: run Rest server \
				 before building Mountain",
				Vs.display()
			));
		}

		let Roots =
			crate::Tauri::Materialize_Static_Application_At::Sources(Base);

		let Root_Count = Roots.len();

		let mut Files: Vec<File> = Vec::new();

		for (Source, Destination) in Roots {
			let Canonical =
				std::fs::canonicalize(&Source).map_err(|Error| {
					format!(
						"Static/Application: canonicalize {}: {Error}",
						Source.display()
					)
				})?;

			let Prefix = Spatial::Path::Slash::Fn(&Destination)
				.trim_end_matches('/')
				.to_string();

			let Meta = std::fs::metadata(&Canonical).map_err(|Error| {
				format!(
					"Static/Application: metadata {}: {Error}",
					Canonical.display()
				)
			})?;

			if Meta.is_dir() {
				Walk(&Canonical, &Prefix, &mut Files)?;
			} else {
				Files.push(File {
					Source: Canonical,

					Destination: Prefix,

					Bytes: Meta.len(),
				});
			}
		}

		Files.sort_by(|Left, Right| Left.Destination.cmp(&Right.Destination));

		for Pair in Files.windows(2) {
			if Pair[0].Destination == Pair[1].Destination {
				return Err(format!(
					"embedded frontend: duplicate destination `{}` collides \
					 with `{}`",
					Pair[1].Destination, Pair[0].Destination
				));
			}
		}

		let Total_Bytes = Files.iter().map(|Each| Each.Bytes).sum();

		Ok(Plan::Ready(Ready {
			Base: Base.to_path_buf(),

			Target: Base.join(Target_Relative),

			Files,

			Total_Bytes,

			Roots: Root_Count,
		}))
	}
}

/// Add every leaf file under `Dir` as `Prefix/<relative>`.
fn Walk(Dir: &Path, Prefix: &str, Files: &mut Vec<File>) -> Result<(), String> {
	let Entries = std::fs::read_dir(Dir).map_err(|Error| {
		format!("Static/Application: read {}: {Error}", Dir.display())
	})?;

	for Entry in Entries {
		let Entry = Entry.map_err(|Error| {
			format!("Static/Application: read {}: {Error}", Dir.display())
		})?;

		let Path = Entry.path();

		let Name = Entry.file_name().to_string_lossy().into_owned();

		let Child = format!("{Prefix}/{Name}");

		let Meta = std::fs::symlink_metadata(&Path).map_err(|Error| {
			format!("Static/Application: metadata {}: {Error}", Path.display())
		})?;

		if Meta.is_dir() {
			Walk(&Path, &Child, Files)?;
		} else {
			let Bytes = match std::fs::metadata(&Path) {
				Ok(Target) => Target.len(),

				Err(_) => Meta.len(),
			};

			Files.push(File { Source: Path, Destination: Child, Bytes });
		}
	}

	Ok(())
}

/// Ensure `Dir` exists as a real directory below `Root`, replacing a stale
/// non-directory component (file or symlink) strictly below `Root`.
pub(crate) fn Ensure_Directory(Root: &Path, Dir: &Path) -> io::Result<()> {
	std::fs::create_dir_all(Root)?;

	let Relative = Dir.strip_prefix(Root).map_err(|_| {
		io::Error::new(
			io::ErrorKind::InvalidInput,
			format!(
				"destination {} is not below the materialization root {}",
				Dir.display(),
				Root.display()
			),
		)
	})?;

	let mut Current = Root.to_path_buf();

	for Part in Relative.components() {
		let Component::Normal(Part) = Part else {
			continue;
		};

		Current.push(Part);

		match std::fs::symlink_metadata(&Current) {
			Ok(Meta) => {
				if Meta.is_dir() && !Meta.file_type().is_symlink() {
					continue;
				}

				// Another worker may have replaced the same stale component
				// concurrently; a `NotFound` removal means the directory is
				// already gone and `create_dir_all` below is idempotent.
				match std::fs::remove_file(&Current) {
					Ok(()) => {},

					Err(Remove) if Remove.kind() == io::ErrorKind::NotFound => {
					},

					Err(Remove) => return Err(Remove),
				}

				std::fs::create_dir_all(&Current)?;
			},

			Err(Error) if Error.kind() == io::ErrorKind::NotFound => {
				std::fs::create_dir_all(&Current)?;
			},

			Err(Error) => return Err(Error),
		}
	}

	Ok(())
}

/// Copy one source file to `Dest` under destination root `Root`.
///
/// Incrementally skips an unchanged regular destination, replaces a stale
/// destination of another kind, and writes atomically through a unique
/// sibling temporary file that carries the source's modified time.
///
/// # Errors
///
/// Returns the failing path and OS error when the source cannot be read,
/// a parent cannot be created, the copy fails, or the rename fails.
pub(crate) fn Copy_File(
	Source: &Path,

	Dest: &Path,

	Root: &Path,
) -> io::Result<Copy_Outcome> {
	let Source_Meta = std::fs::metadata(Source).map_err(|Error| {
		io::Error::new(
			Error.kind(),
			format!("copy {}: metadata: {Error}", Source.display()),
		)
	})?;

	let Bytes = Source_Meta.len();

	let Source_Modified = Source_Meta.modified().ok();

	if let Some(Parent) = Dest.parent() {
		if !Parent.as_os_str().is_empty() {
			Ensure_Directory(Root, Parent).map_err(|Error| {
				io::Error::new(
					Error.kind(),
					format!(
						"copy {} to {}: create parent: {Error}",
						Source.display(),
						Dest.display()
					),
				)
			})?;
		}
	}

	match std::fs::symlink_metadata(Dest) {
		Ok(Existing) => {
			if Existing.file_type().is_symlink() {
				// A stale symlink at the destination is removed first: the
				// rename would otherwise replace the link itself on Unix and
				// fail on Windows, and `copy` would write through it.
				std::fs::remove_file(Dest)?;
			} else if Existing.is_dir() {
				// A destination that exists as a directory (a stale layout) is
				// replaced, not merged into.
				std::fs::remove_dir_all(Dest)?;
			} else if Existing.len() == Bytes
				&& Source_Modified.is_some()
				&& Existing.modified().ok() == Source_Modified
			{
				return Ok(Copy_Outcome::Skipped { Bytes });
			}
		},

		Err(Error) if Error.kind() == io::ErrorKind::NotFound => {},

		Err(Error) => return Err(Error),
	}

	let Temp = Temp_Sibling(Dest);

	if let Err(Error) = (|| -> io::Result<()> {
		std::fs::copy(Source, &Temp)?;

		// Preserve the source mtime explicitly so the next run's
		// size+mtime gate skips this file on every platform, not only where
		// `fs::copy` happens to preserve timestamps.
		if let Some(Modified) = Source_Modified {
			std::fs::OpenOptions::new()
				.write(true)
				.open(&Temp)?
				.set_modified(Modified)?;
		}

		Ok(())
	})() {
		let _ = std::fs::remove_file(&Temp);

		return Err(io::Error::new(
			Error.kind(),
			format!("copy {} to {}: {Error}", Source.display(), Dest.display()),
		));
	}

	match std::fs::rename(&Temp, Dest) {
		Ok(()) => Ok(Copy_Outcome::Copied { Bytes }),

		Err(First) => {
			// Windows refuses to rename onto an existing file; replace the
			// target once and retry.
			match std::fs::remove_file(Dest) {
				Ok(()) => {},

				Err(Remove) if Remove.kind() == io::ErrorKind::NotFound => {},

				Err(Remove) => {
					let _ = std::fs::remove_file(&Temp);

					return Err(io::Error::new(
						Remove.kind(),
						format!(
							"replace {}: rename failed: {First}; remove existing \
							 failed: {Remove}",
							Dest.display()
						),
					));
				},
			}

			match std::fs::rename(&Temp, Dest) {
				Ok(()) => Ok(Copy_Outcome::Copied { Bytes }),

				Err(Second) => {
					let _ = std::fs::remove_file(&Temp);

					Err(io::Error::new(
						Second.kind(),
						format!(
							"replace {}: rename failed: {First}; retry: {Second}",
							Dest.display()
						),
					))
				},
			}
		},
	}
}

/// A collision-free temporary sibling beside `At` (the
/// `Hosted::File::Writes::WriteAtomic` scheme), unique across threads and processes.
fn Temp_Sibling(At: &Path) -> PathBuf {
	static NEXT: AtomicU64 = AtomicU64::new(0);

	let Name = At
		.file_name()
		.map(|Name| Name.to_string_lossy().into_owned())
		.unwrap_or_else(|| String::from("file"));

	let Unique = NEXT.fetch_add(1, Ordering::Relaxed);

	At.with_file_name(format!(".{Name}.{}.{Unique}.tmp", std::process::id()))
}

#[cfg(test)]
mod Tests {
	use super::{Copy_File, Copy_Outcome};

	fn Sandbox(Name: &str) -> std::path::PathBuf {
		let Root = std::env::temp_dir()
			.join(format!("land-asset-plan-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("sandbox");

		Root
	}

	#[test]
	fn copy_file_skips_unchanged_preserves_mtime_and_leaves_no_temporary() {
		let Root = Sandbox("incremental");

		let Source = Root.join("source.txt");

		let Dest = Root.join("out/nested/dest.txt");

		std::fs::write(&Source, "one").expect("source");

		let Target = Root.join("out");

		assert_eq!(
			Copy_File(&Source, &Dest, &Target).expect("first copy"),
			Copy_Outcome::Copied { Bytes: 3 }
		);

		assert_eq!(std::fs::read_to_string(&Dest).expect("dest"), "one");

		let Source_Mtime =
			std::fs::metadata(&Source).expect("src").modified().expect("mtime");

		let Dest_Mtime =
			std::fs::metadata(&Dest).expect("dst").modified().expect("mtime");

		assert_eq!(Dest_Mtime, Source_Mtime, "copy preserves the source mtime");

		assert_eq!(
			Copy_File(&Source, &Dest, &Target).expect("second copy"),
			Copy_Outcome::Skipped { Bytes: 3 }
		);

		assert_eq!(
			std::fs::metadata(&Dest).expect("dst").modified().expect("mtime"),
			Dest_Mtime,
			"unchanged file keeps its mtime"
		);

		// No temporary sibling is left behind in the destination directory.
		let Leftovers: Vec<String> =
			std::fs::read_dir(Dest.parent().expect("parent"))
				.expect("read parent")
				.flatten()
				.map(|Entry| Entry.file_name().to_string_lossy().into_owned())
				.filter(|Name| Name.ends_with(".tmp"))
				.collect();

		assert!(Leftovers.is_empty(), "temporary leftovers: {Leftovers:?}");

		// A changed source (different bytes/length) replaces the destination.
		std::fs::write(&Source, "two-longer").expect("rewrite source");

		assert_eq!(
			Copy_File(&Source, &Dest, &Target).expect("third copy"),
			Copy_Outcome::Copied { Bytes: 10 }
		);

		assert_eq!(std::fs::read_to_string(&Dest).expect("dest"), "two-longer");

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn copy_file_replaces_stale_kinds_and_stale_parent_components() {
		let Root = Sandbox("kinds");

		let Target = Root.join("out");

		std::fs::create_dir_all(&Target).expect("target");

		let Source = Root.join("source.txt");

		std::fs::write(&Source, "file").expect("source");

		// A stale directory where the source is a file is replaced.
		let Dir_Dest = Target.join("dir-dest");

		std::fs::create_dir_all(Dir_Dest.join("stale")).expect("stale dir");

		std::fs::write(Dir_Dest.join("stale/child.txt"), "stale")
			.expect("child");

		Copy_File(&Source, &Dir_Dest, &Target).expect("file over dir");

		assert_eq!(
			std::fs::read_to_string(&Dir_Dest).expect("file copied"),
			"file"
		);

		// A stale file where a parent directory is needed is replaced.
		let Blocked = Target.join("blocked");

		std::fs::write(&Blocked, "stale file").expect("stale file");

		let Nested = Blocked.join("deeper/leaf.txt");

		Copy_File(&Source, &Nested, &Target).expect("file under stale parent");

		assert_eq!(
			std::fs::read_to_string(&Nested).expect("nested copied"),
			"file"
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
