//! # LibraryMountain::IPC::Cancellation::State::CurrentRequest: task-local request
//!
//! ## Contract
//!
//! - `Const`: the admitted request's correlation id and the registry it lives
//!   in, published to the task-local by `Scoped::Fn` around the dispatch future
//!   and read by `BindCurrent::Fn` from inside a handler.
//!
//! ## Limits
//!
//! - Task-local; `BindCurrent::Fn` is a no-op outside a `Scoped::Fn` future.

tokio::task_local! {

	/// The admitted request's correlation id and the registry it lives in.
	/// Set once by `Scoped` around the dispatch future; read by `BindCurrent`
	/// from inside a handler.
	pub static Const: (String, Registry::StateRegistryType);
}

use super::Registry;
