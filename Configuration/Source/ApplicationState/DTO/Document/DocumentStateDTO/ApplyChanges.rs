//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::ApplyChanges: ApplyChanges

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
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::Enum as ApplyOutcome;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::ApplyDeltaChanges::Fn as ApplyDeltaChanges;

impl Struct {
	/// Applies a set of changes to the document, as either a full-text
	/// replacement or a collection of delta changes.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::InvalidArgument` when `ChangesValue` is
	/// neither a change array nor a string.
	pub fn ApplyChanges(
		&mut self,

		NewVersion:i64,

		ChangesValue:&Value,

		IsDirtyAfterChange:bool,
	) -> Result<ApplyOutcome, Error_Common::Enum> {
		// Ignore stale changes: the caller must not forward them.
		if NewVersion <= self.Version {
			return Ok(ApplyOutcome::Stale);
		}

		// Attempt to deserialize as an array of delta changes first. Borrowing
		// the value avoids cloning the whole change payload on every delta.
		match Vec::<RPCModelContentChangeDTO>::deserialize(ChangesValue) {
			Ok(RPCChange) => {
				dev_log!(
					"model",
					"applying {} delta change(s) to document {}",
					RPCChange.len(),
					self.URI
				);

				self.Lines =
					ApplyDeltaChanges(&self.Lines, &self.EOL, &RPCChange);
			},

			_ => {
				match ChangesValue.as_str() {
					Some(FullText) => {
						// If it's not deltas, check if it's a full text
						// replacement.
						let (NewLines, NewEOL) =
							AnalyzeTextLinesAndEOL(FullText);

						self.Lines = NewLines;

						self.EOL = NewEOL;
					},

					_ => {
						return Err(Error_Common::Enum::InvalidArgument {
							ArgumentName:"ChangesValue".into(),

							Reason:format!(
								"Invalid change format for {}: expected \
								 string or RPCModelContentChangeDTO array.",
								self.URI
							),
						});
					},
				}
			},
		}

		// Update metadata after changes have been applied.
		self.Version = NewVersion;

		self.VersionIdentifier += 1;

		// The workbench already knows whether the model is dirty after this
		// change (an undo back to the saved state is not), so take its answer
		// rather than assuming every change dirties the document.
		self.IsDirty = IsDirtyAfterChange;

		Ok(ApplyOutcome::Applied)
	}
}
