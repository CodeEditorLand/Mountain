//! # LibraryMountain::Vine::Server::RendererService::Contract::RendererConnection: one renderer connection
//!
//! ## Contract
//!
//! - `Struct { ChannelID, ActiveOperations, Outbound, WatchFilter }`: one
//!   renderer connection: its channel id, cancellation table and outbound frame
//!   sink. Connection `0` has no sink (unary calls).
//!
//! ## Limits
//!
//! - Holds no request logic; the service reads and mutates the fields.

/// One renderer connection: its channel id, cancellation table and outbound
/// frame sink. Connection `0` has no sink (unary calls).
pub(in super::super) struct ContractRendererConnection {
	/// Registry-assigned channel id, carried on every outbound `Envelope`.
	pub(in super::super) ChannelID: u64,

	/// In-flight requests of this connection, keyed by the wire
	/// `RequestIdentifier`; cancelled on `Cancel`, stream close and
	/// `cancel_operation`.
	pub(in super::super) ActiveOperations:
		Arc<BBTreeMap<u64, tokio_util::sync::CancellationToken>>,

	/// Outbound `Envelope` sender for an attached stream (`open_stream` or
	/// `watch`); `None` for the unary connection.
	pub(in super::super) Outbound: Option<tokio::sync::mpsc::Sender<Envelope>>,

	/// Event channel filter for a `watch` connection; `None` for
	/// `open_stream` and unary traffic.
	pub(in super::super) WatchFilter: Option<String>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use Vine::Generated::Envelope;
