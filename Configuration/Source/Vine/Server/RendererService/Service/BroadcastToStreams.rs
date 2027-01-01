//! # LibraryMountain::Vine::Server::RendererService::Service::BroadcastToStreams: fan out emits
//!
//! ## Contract
//!
//! - `Fn(Connections, Channel, Payload) -> Result<(), String>`: fans one
//!   Mountain emit to every attached renderer stream as an `Envelope`
//!   `Notification` frame.
//!
//! ## Limits
//!
//! - Returns an error when no attached stream is eligible for `Channel` or when
//!   none of the eligible streams accepts the frame.

/// Fans one Mountain emit to every attached renderer stream as an `Envelope`
/// `Notification` frame.
///
/// # Errors
///
/// Returns an error when no attached stream is eligible for `Channel` or when
/// none of the eligible streams accepts the frame.
pub(in super::super) fn Fn(
	Connections: &Arc<
		RwLock<
			BBTreeMap<u64, Arc<RendererConnection::ContractRendererConnection>>,
		>,
	>,

	Channel: &str,

	Payload: Value,
) -> Result<(), String> {
	let Parameter =
		serde_json::to_vec(&Payload).map_err(|Error| Error.to_string())?;

	let Guard = Connections.read();

	let mut Eligible = 0usize;

	let mut Delivered = 0usize;

	let mut LastError: Option<String> = None;

	for (ChannelID, Connection) in Guard.iter() {
		let Some(Outbound) = &Connection.Outbound else {
			continue;
		};

		if let Some(Filter) = &Connection.WatchFilter {
			if !FilterMatches::Fn(Filter, Channel) {
				continue;
			}
		}

		Eligible += 1;

		match Outbound.try_send(Envelope {
			channel_id: *ChannelID,

			payload: Some(EnvelopePayload::Notification(GenericNotification {
				method: Channel.to_string(),

				parameter: Parameter.clone(),
			})),
		}) {
			Ok(()) => Delivered += 1,

			Err(Error) => {
				LastError = Some(Error.to_string());
			},
		}
	}

	if Eligible == 0 {
		return Err(format!(
			"gRPCRendererTransport: no renderer stream attached; cannot emit \
			 '{}'",
			Channel
		));
	}

	if Delivered == 0 {
		return Err(format!(
			"gRPCRendererTransport: renderer stream is not accepting frames \
			 for '{}': {}",
			Channel,
			LastError.unwrap_or_else(|| "no receiver".to_string())
		));
	}

	Ok(())
}

use std::sync::Arc;

use parking_lot::RwLock;
use serde_json::Value;
use Vine::Generated::{
	Envelope,
	GenericNotification,
	envelope::Payload as EnvelopePayload,
};
use bbtree::unsync::BBTreeMap;

use super::super::{Contract::RendererConnection, Protocol::FilterMatches};
