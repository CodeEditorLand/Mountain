//! # LibraryMountain::RPC::Cocoon::CocoonService::CHANNEL_REGISTRY: process-wide channel registry

lazy_static! {

	/// Process-wide map from channel_id → outbound `Envelope` sender.
	/// Callers that hold a channel_id can push frames back to the Cocoon
	/// peer over the bidirectional stream without touching the original
	/// `open_channel_from_mountain` future.
	pub(crate) static ref Const:
		BBTreeMap<u64, mpsc::Sender<Vine::Generated::Envelope>> =
		BBTreeMap::new();
}

use bbtree::BBTreeMap;

use lazy_static::lazy_static;

use tokio::sync::mpsc;
