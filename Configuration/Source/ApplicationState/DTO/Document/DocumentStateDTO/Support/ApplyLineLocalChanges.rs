//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::ApplyLineLocalChanges: ApplyLineLocalChanges

use bbtree::unsync::BBTreeMap;
use Common::Error::Common as Error_Common;
use Common::Utility::URLSerializationHelper;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use url::Url;
use crate::ApplicationState::Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL;
use crate::dev_log;
use crate::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct as RPCModelContentChangeDTO;
use crate::ApplicationState::DTO::Document::RPCRangeDTO::Struct as RPCRangeDTO;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::CharColumnToByteOffset::Fn as CharColumnToByteOffset;

/// Applies line-local deltas by editing cloned lines in place.
///
/// Changes are grouped per line and applied in reverse column order so an
/// earlier edit on the same line does not shift the columns of a later one.
pub(in super::super) fn Fn(
	Lines:&[String],

	RPCChange:&[RPCModelContentChangeDTO],
) -> Vec<String> {
	let mut Result = Lines.to_vec();

	let mut ByLine:BBTreeMap<usize, Vec<&RPCModelContentChangeDTO>> =
		BBTreeMap::new();

	for Change in RPCChange {
		ByLine.entry(Change.Range.StartLineNumber).or_default().push(Change);
	}

	for (LineNumber, mut Changes) in ByLine {
		let Line = &mut Result[LineNumber];

		Changes.sort_by(|a, b| b.Range.StartColumn.cmp(&a.Range.StartColumn));

		for Change in Changes {
			let Start = CharColumnToByteOffset(Line, Change.Range.StartColumn);

			let End = CharColumnToByteOffset(Line, Change.Range.EndColumn);

			if Start > End || End > Line.len() {
				dev_log!(
					"model",
					"error: invalid line-local range on line {}: start ({}) > \
					 end ({}) or beyond line length {}",
					LineNumber,
					Start,
					End,
					Line.len()
				);

				continue;
			}

			Line.replace_range(Start..End, &Change.Text);
		}
	}

	Result
}
