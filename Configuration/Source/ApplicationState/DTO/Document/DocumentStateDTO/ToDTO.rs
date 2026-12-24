//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::ToDTO: ToDTO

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

impl Struct {
	/// Converts the struct to a `serde_json::Value`, useful for notifications.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::SerializationError` when serialisation
	/// fails.
	pub fn ToDTO(&self) -> Result<Value, Error_Common::Enum> {
		serde_json::to_value(self).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:Error.to_string(),
			}
		})
	}
}
