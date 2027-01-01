//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels: output channel table
//!
//! ## Contract
//!
//! - `SurfaceOutputChannels`: holds `OutputChannels`, the channel table keyed
//!   by channel id.
//!   - Default (`not(feature = "ReactorOutput")`): an `Arc<BBTreeMap<String,
//!     OutputChannelStateDTO>>` mutated in place through the map's latches.
//!   - `ReactorOutput`: a cheaply cloneable per-aggregate reactor handle
//!     (`Reactor::Handle::Handle`). The typed `OutputChannelsReactor` solely
//!     owns the table once started and publishes an immutable snapshot through
//!     `Reactor::Latest`. Reads borrow the latest snapshot with no mutex; each
//!     mutation is a typed command sent through the handle's async write gate.
//! - `GetAll() -> BBTreeMap<String, OutputChannelStateDTO>`: clones every
//!   stored channel.
//! - `Get(<ID>) -> Option<OutputChannelStateDTO>`: clones the channel under
//!   `<ID>`, or `None` when absent.
//! - `AddOrUpdate(<ID>, <Channel>) -> ()`: inserts or replaces the channel.
//! - `Remove(<ID>) -> ()`, `Clear() -> ()`, `Count() -> usize` and
//!   `Contains(<ID>) -> bool`: mutate and report the table.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored channel.
//! - Refuses an unknown `<ID>`: `Get` returns `None` (mechanism: `Option`).
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorOutput` the writers `AddOrUpdate`, `Remove` and `Clear` are
//!   `async fn`: each awaits the owning actor's reply after the new snapshot
//!   has been published. Their default-mode signatures and bodies are
//!   unchanged. In-scope writers in `OutputProvider` and `SkyEmit::Output` are
//!   adapted with `cfg` branches; their feature-on forms are async too.
//! - All readers (`GetAll`, `Get`, `Count`, `Contains`) keep their synchronous
//!   signatures in both modes.
//! - `Default` never spawns a task: a reactor-mode handle starts with an empty
//!   snapshot and lazily starts its actor on the first async write through a
//!   shared `tokio::sync::OnceCell`, so `OutputChannels::default()` is valid
//!   outside a Tokio runtime.
//!
//! ## Limits
//!
//! - `GetAll` collects into a `BBTreeMap`, so its iteration order is
//!   unspecified.
//! - Does not validate `<Channel>` or cap the number of channels.
//! - Reactor mode snapshots share unchanged channels through `Arc`; a mutation
//!   publishes a new snapshot and clones only the touched channel DTO (its
//!   buffer included) for that snapshot.

/// Output channels state containing channels by ID.
#[derive(Clone)]
pub struct SurfaceOutputChannels {
	/// Output channels organized by ID.
	///
	/// Default mode: shared map mutated in place. `ReactorOutput`: handle to
	/// the output channels reactor, which owns the map after start.
	#[cfg(not(feature = "ReactorOutput"))]
	pub OutputChannels: Arc<BBTreeMap<String, OutputChannelStateDTO>>,

	/// Output channels organized by ID.
	///
	/// `ReactorOutput` mode: handle reading the reactor's latest immutable
	/// snapshot and sending it typed channel commands.
	#[cfg(feature = "ReactorOutput")]
	pub OutputChannels: Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod GetAll;

pub mod Get;

pub mod AddOrUpdate;

pub mod Remove;

pub mod Clear;

pub mod Count;

pub mod Contains;

/// Typed output channels reactor (only compiled under `ReactorOutput`).
#[cfg(feature = "ReactorOutput")]
pub mod Reactor;

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	dev_log,
};
