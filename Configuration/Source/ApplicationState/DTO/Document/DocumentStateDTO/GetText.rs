//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::GetText: GetText

impl Struct {

	/// Reconstructs the full text content of the document from its lines.
	pub fn GetText(&self) -> String { self.Lines.join(&self.EOL) }
}

use bbtree::unsync::BBTreeMap;

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			DocumentStateDTO::Struct,
			RPCModelContentChangeDTO::Struct as RPCModelContentChangeDTO,
			RPCRangeDTO::Struct as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
