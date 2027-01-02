//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Documents::TextDiffChanges: computes line-level text-diff changes between two documents

/// Computes line-level text-diff changes between two documents.
///
/// The common prefix and suffix are trimmed first, then an LCS walk emits
/// contiguous changed blocks. Very large remainders fall back to one coarse
/// block and report `MayBeIncomplete`. Every change also carries
/// character-level `InnerChanges` for its paired lines (see
/// `TextDiffInnerChanges`).
pub(crate) fn Fn(
	Original:&[String],

	Modified:&[String],

	IgnoreWhitespace:bool,
) -> (Vec<Common::Workspace::DTO::TextDiff::TextDiffChange::TextDiffTextDiffChange>, bool){
	let Normalize = |Line: &String| {
		if IgnoreWhitespace { Line.trim().to_string() } else { Line.clone() }
	};

	let A: Vec<String> = Original.iter().map(Normalize).collect();

	let B: Vec<String> = Modified.iter().map(Normalize).collect();

	let (N, M) = (A.len(), B.len());

	let mut Prefix = 0usize;

	while Prefix < N && Prefix < M && A[Prefix] == B[Prefix] {
		Prefix += 1;
	}

	let mut Suffix = 0usize;

	while Suffix < N.saturating_sub(Prefix)
		&& Suffix < M.saturating_sub(Prefix)
		&& A[N - 1 - Suffix] == B[M - 1 - Suffix]
	{
		Suffix += 1;
	}

	let (ALen, BLen) = (N - Prefix - Suffix, M - Prefix - Suffix);

	let mut Changes = Vec::new();

	if ALen == 0 && BLen == 0 {
		return (Changes, false);
	}

	if ALen > 2000 || BLen > 2000 {
		Changes.push(
			Common::Workspace::DTO::TextDiff::TextDiffChange::TextDiffTextDiffChange {
				InnerChanges:TextDiffInnerChanges(
					Original,

					Modified,

					Prefix,

					N - Suffix,

					Prefix,

					M - Suffix,
				),

				ModifiedRange:LineRange(Prefix, M - Suffix),

				OriginalRange:LineRange(Prefix, N - Suffix),
			},
		);

		return (Changes, true);
	}

	let A = &A[Prefix..N - Suffix];

	let B = &B[Prefix..M - Suffix];

	let mut Table = vec![vec![0u32; BLen + 1]; ALen + 1];

	for I in (0..ALen).rev() {
		for J in (0..BLen).rev() {
			Table[I][J] = if A[I] == B[J] {
				Table[I + 1][J + 1] + 1
			} else {
				Table[I + 1][J].max(Table[I][J + 1])
			};
		}
	}

	let (mut I, mut J) = (0usize, 0usize);

	while I < ALen || J < BLen {
		if I < ALen && J < BLen && A[I] == B[J] {
			I += 1;

			J += 1;

			continue;
		}

		let (StartI, StartJ) = (I, J);

		while I < ALen || J < BLen {
			if I < ALen && J < BLen && A[I] == B[J] {
				break;
			}

			if I < ALen && (J >= BLen || Table[I + 1][J] >= Table[I][J + 1]) {
				I += 1;
			} else if J < BLen {
				J += 1;
			} else {
				break;
			}
		}

		Changes.push(
			Common::Workspace::DTO::TextDiff::TextDiffChange::TextDiffTextDiffChange {
				InnerChanges:TextDiffInnerChanges(
					Original,

					Modified,

					Prefix + StartI,

					Prefix + I,

					Prefix + StartJ,

					Prefix + J,
				),

				ModifiedRange:LineRange(Prefix + StartJ, Prefix + J),

				OriginalRange:LineRange(Prefix + StartI, Prefix + I),
			},
		);
	}

	(Changes, false)
}

#[cfg(test)]
mod Tests {
	use super::Fn as TextDiffChanges;

	fn Lines(Text: &str) -> Vec<String> {
		Text.split('\n').map(str::to_string).collect()
	}

	/// A changed paired line carries one character-level change with the
	/// common prefix/suffix trimmed and zero-based UTF-16 columns.
	#[test]
	fn PairedChangedLinesCarryInnerChanges() {
		let Original = Lines("alpha\nlet value = 1;\nomega");

		let Modified = Lines("alpha\nlet value = 2;\nomega");

		let (Changes, Incomplete) =
			TextDiffChanges(&Original, &Modified, false);

		assert!(!Incomplete);

		assert_eq!(Changes.len(), 1);

		let Inner = Changes[0].InnerChanges.as_ref().expect("inner changes");

		assert_eq!(Inner.len(), 1);

		assert_eq!(Inner[0].OriginalRange["start"]["line"], 1);

		assert_eq!(Inner[0].OriginalRange["start"]["character"], 12);

		assert_eq!(Inner[0].OriginalRange["end"]["character"], 13);

		assert_eq!(Inner[0].OriginalRange["end"]["line"], 1);

		assert_eq!(Inner[0].ModifiedRange["start"]["line"], 1);

		assert_eq!(Inner[0].ModifiedRange["start"]["character"], 12);

		assert_eq!(Inner[0].ModifiedRange["end"]["character"], 13);
	}

	/// A pure insertion has no paired line and therefore no inner changes.
	#[test]
	fn PureInsertionsHaveNoInnerChanges() {
		let Original = Lines("alpha\nomega");

		let Modified = Lines("alpha\ninserted\nomega");

		let (Changes, Incomplete) =
			TextDiffChanges(&Original, &Modified, false);

		assert!(!Incomplete);

		assert_eq!(Changes.len(), 1);

		assert!(Changes[0].InnerChanges.is_none());
	}

	/// UTF-16 columns count astral characters as two columns.
	#[test]
	fn InnerChangeColumnsAreUTF16() {
		let Original = Lines("a\u{1F600}b");

		let Modified = Lines("a\u{1F600}c");

		let (Changes, _) = TextDiffChanges(&Original, &Modified, false);

		let Inner = Changes[0].InnerChanges.as_ref().expect("inner changes");

		assert_eq!(Inner[0].OriginalRange["start"]["character"], 3);

		assert_eq!(Inner[0].OriginalRange["end"]["character"], 4);
	}
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	DTO::RuntimeDTO,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
	Workspace,
	Workspace::{EditApplier::WorkspaceEditApplier as _, Provider::WorkspaceProviderTrait as _},
};

use async_trait::async_trait;

use globset::GlobBuilder;

use ignore::WalkBuilder;

use serde_json::{Value, json};

use tokio::sync::Notify;

use url::Url;

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::{
	LineRange::Fn as LineRange,
	TextDiffInnerChanges::Fn as TextDiffInnerChanges,
};
