//! # LibraryMountain::IPC::ChannelServer::Registry::KnownUnserved: unserved stock channels projected from generated wire ownership
//!
//! ## Contract
//!
//! - `Const() -> Vec<(&'static str, &'static str)>`: the stock channels that
//!   Mountain does not serve and that are not renderer-owned, projected from the
//!   generated `HandlerRegistry::STOCK_CHANNELS` rows: every `Disabled` row whose
//!   typed reason is neither `SharedProcessOnly` (renderer-owned) nor
//!   `TestFixture`, and whose channel `HasChannel::Fn` does not serve.
//! - `MUST` derive the rows from `HandlerRegistry::STOCK_CHANNELS` and
//!   `HasChannel::Fn`, never a hand list.
//!
//! ## Limits
//!
//! - A channel registered in `Channels::Const` (Mountain-served) is never listed
//!   here even when its stock row is typed `Disabled`; the served table wins.

use crate::IPC::ChannelServer::Registry::HasChannel::Fn as HasChannel;

use crate::IPC::Generated::HandlerRegistry::STOCK_CHANNELS;

/// Stock channels the vanilla workbench may request that Mountain does not serve.
pub fn Const() -> Vec<(&'static str, &'static str)> {

	STOCK_CHANNELS
		.iter()
		.filter(|Row| {
			Row.Disposition == "Disabled"
				&& Row.Reason != "SharedProcessOnly"
				&& Row.Reason != "TestFixture"
				&& !HasChannel(Row.Channel)
		})
		.map(|Row| (Row.Channel, Row.Reason))
		.collect()
}
