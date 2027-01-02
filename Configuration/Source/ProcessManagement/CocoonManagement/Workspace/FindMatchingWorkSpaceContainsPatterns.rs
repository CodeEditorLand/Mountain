//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::FindMatchingWorkSpaceContainsPatterns: workspace pattern matching
//!
//! ## Contract
//!
//! - `Fn(Folders: &[PathBuf], Patterns: &[String]) -> Vec<String>`: returns the
//!   subset of patterns matched by at least one folder entry, deduplicated.
//! - `MUST` bound the walk to depth 3 and 4096 entries per root.
//! - Refuses non-directory folders and unreadable directories by skipping them
//!   (mechanism: `is_dir` check / `match` on `read_dir`).
//!
//! ## Limits
//!
//! - Preserves the order of `Patterns`; a duplicate collapses to its first
//!   matched occurrence.
//! - Does not match entries below depth 3 or beyond 4096 entries per root.
//! - Does not report errors.

/// Returns the subset of `Patterns` for which at least one workspace folder
/// contains a matching file or directory.
///
/// Patterns follow VS Code's `workspaceContains:<pattern>` activation-event
/// interpretation: a bare filename matches a root entry, a slash-separated
/// path matches that relative path, and `*`/`**`/`?` globs are matched
/// segment-by-segment (`\` escapes a glob character within a segment).
/// Matching is bounded to depth 3 and 4096 entries per workspace root.
pub(crate) fn Fn(
	Folders: &[std::path::PathBuf],

	Patterns: &[String],
) -> Vec<String> {
	const MaxEntriesPerRoot: usize = 4096;

	// Keep the caller's pattern order (a `BBTreeSet` returned the patterns in
	// random hash order, so the activation events fired in a different order
	// on every boot). `Seen` still collapses duplicates.
	let mut Matched: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Folder in Folders {
		if !Folder.is_dir() {
			continue;
		}

		// Collect up to MaxEntriesPerRoot paths relative to the folder.
		let mut Entries: Vec<String> = Vec::new();

		let mut Stack: Vec<(std::path::PathBuf, usize)> =
			vec![(Folder.clone(), 0)];

		while let Some((Current, Depth)) = Stack.pop() {
			if Entries.len() >= MaxEntriesPerRoot {
				break;
			}

			let ReadDirResult = std::fs::read_dir(&Current);

			let ReadDir = M!(Take_Ok_Or(ReadDirResult, R, _, continue));

			for Entry in ReadDir.flatten() {
				if Entries.len() >= MaxEntriesPerRoot {
					break;
				}

				let Path = Entry.path();

				let Relative = match Path.strip_prefix(Folder) {
					Ok(R) => Spatial::Path::Slash::Fn(&R.to_string_lossy()),

					Err(_) => continue,
				};

				let IsDir =
					Entry.file_type().map(|T| T.is_dir()).unwrap_or(false);

				Entries.push(Relative.clone());

				if IsDir
					&& Depth + 1 < {
						let Eliminated: usize = 3;

						Eliminated
					} {
					Stack.push((Path, Depth + 1));
				}
			}
		}

		for Pattern in Patterns {
			if Seen.contains(Pattern) {
				continue;
			}

			if super::PatternMatchesAnyEntry::Fn(Pattern, &Entries) {
				Seen.insert(Pattern.clone());

				Matched.push(Pattern.clone());
			}
		}
	}

	Matched
}

use bbtree::unsync::BBTreeSet;
