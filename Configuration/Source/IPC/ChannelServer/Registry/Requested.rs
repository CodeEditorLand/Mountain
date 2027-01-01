//! # LibraryMountain::IPC::ChannelServer::Registry::Requested: requested-channel classification and gap detection over generated wire ownership
//!
//! ## Contract
//!
//! - `Classify(Name) -> Option<&'static str>`: `Some("Mountain")` when
//!   `HasChannel::Fn(Name)` serves the channel, `Some("Renderer")` when
//!   `RendererChannels::Const()` owns it, `Some("Unserved")` when
//!   `KnownUnserved::Const()` owns it, and `None` when no owner classifies the
//!   channel.
//! - `Gaps(Requested) -> Vec<String>`: every requested channel name `Classify`
//!   returns `None` for; an unclassified requested channel is a gap and the
//!   requested-channel gate fails on any gap.
//! - `MUST` derive every classification from `HasChannel`, `RendererChannels`
//!   and `KnownUnserved`, never a hand list.
//!
//! ## Limits
//!
//! - Classifies only; the caller owns collecting the requested channel names.

use crate::IPC::ChannelServer::Registry::{
	HasChannel::Fn as HasChannel,
	KnownUnserved,
	RendererChannels,
};

/// Classify one requested channel as `Mountain`, `Renderer`, `Unserved` or
/// unclassified (`None`).
pub fn Classify(Name: &str) -> Option<&'static str> {
	if HasChannel(Name) {
		return Some("Mountain");
	}

	if RendererChannels::Const().iter().any(|(Channel, _)| *Channel == Name) {
		return Some("Renderer");
	}

	if KnownUnserved::Const().iter().any(|(Channel, _)| *Channel == Name) {
		return Some("Unserved");
	}

	None
}

/// Every requested channel name with no owner classification.
pub fn Gaps(Requested: &[&str]) -> Vec<String> {
	Requested
		.iter()
		.filter(|Name| Classify(Name).is_none())
		.map(|Name| (*Name).to_string())
		.collect()
}
