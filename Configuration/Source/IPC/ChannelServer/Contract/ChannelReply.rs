//! # LibraryMountain::IPC::ChannelServer::Contract::ChannelReply: `{ frame?: number[], batch?: string }` reply for one invoked frame or one compact batch invoke

/// `{ frame?: number[], batch?: string }` reply for one invoked frame or one
/// compact batch invoke.
#[derive(Clone, Debug, Serialize)]
pub struct ContractChannelReply {
	/// Reply frame bytes; omitted when the frame needs no immediate answer.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub frame: Option<Vec<u8>>,

	/// Base64 length-prefixed reply frames for a batched invoke, in
	/// request-frame arrival order (frames that produced no reply are absent);
	/// omitted for single-frame replies.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub batch: Option<String>,
}

use serde::Serialize;
