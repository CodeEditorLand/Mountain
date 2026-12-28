//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::MaxLanguageIDLength: MaxLanguageIDLength

/// Maximum language identifier string length
pub(crate) const Const:usize = 128;

use bbtree::unsync::BBTreeMap;

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			RPCModelContentChangeDTO::Struct as RPCModelContentChangeDTO,
			RPCRangeDTO::Struct as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
