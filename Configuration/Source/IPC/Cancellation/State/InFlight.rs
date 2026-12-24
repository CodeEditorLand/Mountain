//! # LibraryMountain::IPC::Cancellation::State::InFlight: admitted request record
//!
//! ## Contract
//!
//! - `Struct { Command, Channel, Cancelled, Bound }`: one admitted request,
//!   keyed by correlation id.
//!
//! ## Limits
//!
//! - Plain data: the registry guards lifetime; `Bound` starts as `Unbound`.

use std::sync::{
	Arc,
	Mutex,
	atomic::AtomicBool,
};

use super::Target;

/// One admitted request, keyed by correlation id.
pub struct Struct {
	/// Wire method that produced the request, kept for the cancel log line.
	pub Command:String,

	/// Session the id belongs to (`wind` / `sky`), derived from the id prefix
	/// the sender mints. Empty when the id does not carry a recognised prefix;
	/// an empty channel degrades the envelope's channel guard to id-only.
	pub Channel:String,

	/// Set by [`super::Consume::Fn`] before it fires the family verb, so a
	/// handler that polls the token sees the cancel even when the verb is a
	/// no-op.
	pub Cancelled:Arc<AtomicBool>,

	/// Filled by [`super::BindCurrent::Fn`] once the handler mints its internal
	/// id.
	pub Bound:Arc<Mutex<Target::Enum>>,
}
