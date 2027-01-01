//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::ToDTO: ToDTO

impl DocumentDocumentStateDTO {

	/// Converts the struct to a `serde_json::Value`, useful for notifications.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::SerializationError` when serialisation
	/// fails.
	pub fn ToDTO(&self) -> Result<Value, Error_Common::ErrorCommon> {
		serde_json::to_value(self).map_err(|Error| {
			Error_Common::ErrorCommon::SerializationError {
				Description:Error.to_string(),
			}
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
			DocumentStateDTO::DocumentDocumentStateDTO,
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
