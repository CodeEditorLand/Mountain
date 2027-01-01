//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::MaxLineLength: MaxLineLength

/// Maximum line length to prevent line-based denial of service
pub(crate) const Const:usize = 100_000;

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
