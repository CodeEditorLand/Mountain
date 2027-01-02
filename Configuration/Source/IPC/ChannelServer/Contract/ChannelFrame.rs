//! # LibraryMountain::IPC::ChannelServer::Contract::ChannelFrame: `{ frame: number[] }` payload for the legacy single-frame invoke request and for every server-pushed event

/// `{ frame: number[] }` payload for the legacy single-frame invoke request and
/// for every server-pushed event. A coalesced batch invoke uses
/// `{ batch: string }` (`Contract::FrameBatch`) instead of `frame`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContractChannelFrame {
	/// Raw VQL frame bytes.
	pub frame: Vec<u8>,
}

use serde::{Deserialize, Serialize};
