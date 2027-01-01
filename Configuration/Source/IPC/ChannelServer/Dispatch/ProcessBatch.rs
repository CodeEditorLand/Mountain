//! # LibraryMountain::IPC::ChannelServer::Dispatch::ProcessBatch: ordered compact batch through the channel server
//!
//! ## Contract
//!
//! - `Fn(Shared, Transport, Encoded) -> Result<Vec<Vec<u8>>, String>`: decodes
//!   one compact base64 length-prefixed batch (`Contract::FrameBatch`) and
//!   processes every frame through `Dispatch::ProcessFrame::Fn` in arrival
//!   order, awaiting each frame's handler before beginning the next frame.
//! - `MUST` return every produced reply frame in request-frame arrival order; a
//!   frame that produces no reply (`Begin::None`, a successful `EventListen`)
//!   contributes no entry.
//! - `MUST` fail the whole invoke with a string error when the batch encoding
//!   is malformed or any frame is malformed; earlier frames already processed
//!   keep their side effects, matching the single-frame error semantics.
//!
//! ## Limits
//!
//! - Batch item and byte bounds come from `Contract::FrameBatch` (Transport
//!   Policy); frames are processed sequentially, so a long handler delays later
//!   frames in the same batch, while a later invoke can still cancel/respond
//!   concurrently because the server mutex is released during handler awaits.

/// Decodes one compact batch and returns every produced reply frame in order.
///
/// # Errors
///
/// Returns a string error for malformed batch encoding or a malformed frame;
/// handler failures are encoded as `PromiseError` reply frames.
pub async fn Fn(
	Shared: &Shared,

	Transport: &dyn RendererTransport,

	Encoded: &str,
) -> Result<Vec<Vec<u8>>, String> {
	let Frames = FrameBatch::Decode(Encoded)?;

	let mut Replies: Vec<Vec<u8>> = Vec::new();

	for Frame in Frames {
		if let Some(Reply) = ProcessFrame::Fn(Shared, Transport, &Frame).await?
		{
			Replies.push(Reply);
		}
	}

	Ok(Replies)
}

use crate::{
	IPC::ChannelServer::{
		Contract::{FrameBatch, Shared::ContractShared as Shared},
		Dispatch::ProcessFrame,
	},
	Transport::RendererAdapter::Contract::RendererTransport::ContractRendererTransport as RendererTransport,
};
