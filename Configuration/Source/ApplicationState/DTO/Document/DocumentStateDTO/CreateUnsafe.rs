//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::CreateUnsafe: CreateUnsafe

impl Struct {
	/// Creates a new `Struct` without validation for internal use.
	/// This should only be called with trusted data sources.
	pub fn CreateUnsafe(
		URI:Url,

		LanguageIdentifier:String,

		Lines:Vec<String>,

		EOL:String,

		IsDirty:bool,

		Encoding:String,

		Version:i64,

		VersionIdentifier:i64,
	) -> Self {
		Self {
			EOL,

			Encoding,

			IsDirty,

			IsReadonly:false,

			LanguageIdentifier,

			Lines,

			URI,

			Version,

			VersionIdentifier,
		}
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
