//! # LibraryMountain::IPC::ChannelServer::Registry::RendererChannels: renderer-owned channels projected from generated wire ownership
//!
//! ## Contract
//!
//! - `Const() -> Vec<(&'static str, &'static str)>`: the renderer-owned stock
//!   channels projected from the generated `HandlerRegistry::STOCK_CHANNELS`
//!   rows: every `Disabled` row whose typed reason is `SharedProcessOnly` (the
//!   vanilla workbench registers the channel on its own shared-process side;
//!   Mountain never serves it as a server).
//! - `MUST` derive the rows from `HandlerRegistry::STOCK_CHANNELS`, never a
//!   hand list (mechanism: the one filter call).
//!
//! ## Limits
//!
//! - A channel whose generated stock row is `Mapped` or disabled for another
//!   reason is not renderer-owned; see `KnownUnserved`.

use crate::IPC::Generated::HandlerRegistry::STOCK_CHANNELS;

/// Renderer-owned channels the requested-channel gate accepts as
/// renderer-registered.
pub fn Const() -> Vec<(&'static str, &'static str)> {
	STOCK_CHANNELS
		.iter()
		.filter(|Row| {
			Row.Disposition == "Disabled" && Row.Reason == "SharedProcessOnly"
		})
		.map(|Row| (Row.Channel, Row.Reason))
		.collect()
}
