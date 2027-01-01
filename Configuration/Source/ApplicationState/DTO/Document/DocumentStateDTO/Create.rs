//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Create: Create

impl DocumentDocumentStateDTO {
	/// Creates a new `Struct` from its initial content with
	/// validation.
	///
	/// # Errors
	///
	/// Returns `Error::Common::ErrorCommon` if the URI is empty, the language
	/// identifier exceeds 128 bytes, the document exceeds 1,000,000 lines, or
	/// any line exceeds 100,000 bytes.
	pub fn Create(
		URI: Url,

		LanguageIdentifier: Option<String>,

		Content: String,
	) -> Result<Self, Error_Common::ErrorCommon> {
		// Validate URI is not empty
		if URI.as_str().is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "URI".into(),
				Reason: "URI cannot be empty".into(),
			});
		}

		let LanguageID =
			LanguageIdentifier.unwrap_or_else(|| "plaintext".to_string());

		// Validate language identifier length
		if LanguageID.len() > MaxLanguageIDLength {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "LanguageIdentifier".into(),
				Reason: format!(
					"Language identifier exceeds maximum length of {} bytes",
					MaxLanguageIDLength
				),
			});
		}

		let (Lines, EOL) = AnalyzeTextLinesAndEOL(&Content);

		// Validate document line count
		if Lines.len() > MaxDocumentLines {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Content".into(),
				Reason: format!(
					"Document exceeds maximum line count of {}",
					MaxDocumentLines
				),
			});
		}

		// Validate individual line lengths
		for (Index, Line) in Lines.iter().enumerate() {
			if Line.len() > MaxLineLength {
				return Err(Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName: "Content".into(),
					Reason: format!(
						"Line {} exceeds maximum length of {} bytes",
						Index + 1,
						MaxLineLength
					),
				});
			}
		}

		Ok(Self {
			EOL,

			Encoding: "utf8".to_string(),

			IsDirty: false,

			IsReadonly: false,

			LanguageIdentifier: LanguageID,

			Lines,

			URI,

			Version: 1,

			VersionIdentifier: 1,
		})
	}
}

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			DocumentStateDTO::{
				DocumentDocumentStateDTO,
				Support::{
					MaxDocumentLines::Const as MaxDocumentLines,
					MaxLanguageIDLength::Const as MaxLanguageIDLength,
					MaxLineLength::Const as MaxLineLength,
				},
			},
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
