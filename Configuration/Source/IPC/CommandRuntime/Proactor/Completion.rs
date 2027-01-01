//! # LibraryMountain::IPC::CommandRuntime::Proactor::Completion: one completed command operation

/// A finished command outcome plus the caller's reply channel.
pub struct Struct {
	/// Wire method string of the completed command.
	pub wire: &'static str,

	/// Handler outcome to deliver to the caller.
	pub outcome: Result<Value, String>,

	/// Oneshot that fulfils the waiting `Runtime::Dispatch::Fn` caller.
	pub reply: oneshot::Sender<Result<Value, String>>,
}

use serde_json::Value;
use tokio::sync::oneshot;
