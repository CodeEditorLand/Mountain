//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::CreateUnsafe: CreateUnsafe

impl DocumentDocumentStateDTO {
	/// Creates a new `Struct` without validation for internal use.
	/// This should only be called with trusted data sources.
	pub fn CreateUnsafe(
		URI: Url,

		LanguageIdentifier: String,

		Lines: Vec<String>,

		EOL: String,

		IsDirty: bool,

		Encoding: String,

		Version: i64,

		VersionIdentifier: i64,
	) -> Self {
		Self {
			EOL,

			Encoding,

			IsDirty,

			IsReadonly: false,

			LanguageIdentifier,

			Lines,

			URI,

			Version,

			VersionIdentifier,
		}
	}
}

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			DocumentStateDTO::DocumentDocumentStateDTO,
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
