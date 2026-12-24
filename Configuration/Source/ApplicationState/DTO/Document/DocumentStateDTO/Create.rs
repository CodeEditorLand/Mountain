//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Create: Create

impl Struct {
	/// Creates a new `Struct` from its initial content with
	/// validation.
	///
	/// # Errors
	///
	/// Returns `Error::Common::Enum` if the URI is empty, the language
	/// identifier exceeds 128 bytes, the document exceeds 1,000,000 lines, or
	/// any line exceeds 100,000 bytes.
	pub fn Create(
		URI:Url,

		LanguageIdentifier:Option<String>,

		Content:String,
	) -> Result<Self, Error_Common::Enum> {
		// Validate URI is not empty
		if URI.as_str().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"URI".into(),
				Reason:"URI cannot be empty".into(),
			});
		}

		let LanguageID =
			LanguageIdentifier.unwrap_or_else(|| "plaintext".to_string());

		// Validate language identifier length
		if LanguageID.len() > MaxLanguageIDLength {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"LanguageIdentifier".into(),
				Reason:format!(
					"Language identifier exceeds maximum length of {} bytes",
					MaxLanguageIDLength
				),
			});
		}

		let (Lines, EOL) = AnalyzeTextLinesAndEOL(&Content);

		// Validate document line count
		if Lines.len() > MaxDocumentLines {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Content".into(),
				Reason:format!(
					"Document exceeds maximum line count of {}",
					MaxDocumentLines
				),
			});
		}

		// Validate individual line lengths
		for (Index, Line) in Lines.iter().enumerate() {
			if Line.len() > MaxLineLength {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"Content".into(),
					Reason:format!(
						"Line {} exceeds maximum length of {} bytes",
						Index + 1,
						MaxLineLength
					),
				});
			}
		}

		Ok(Self {
			EOL,

			Encoding:"utf8".to_string(),

			IsDirty:false,

			IsReadonly:false,

			LanguageIdentifier:LanguageID,

			Lines,

			URI,

			Version:1,

			VersionIdentifier:1,
		})
	}
}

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
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::MaxDocumentLines::Const as MaxDocumentLines;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::MaxLineLength::Const as MaxLineLength;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::MaxLanguageIDLength::Const as MaxLanguageIDLength;
