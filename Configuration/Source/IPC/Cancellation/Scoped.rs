//! # LibraryMountain::IPC::Cancellation::Scoped: task-local scope
//!
//! ## Contract
//!
//! - `Fn(Scope, Future) -> Future::Output`: run the dispatch future with the
//!   admitted request published to the `CurrentRequest::Const` task-local.
//!   `None` (an uncorrelated request) runs the future untouched.
//!
//! ## Limits
//!
//! - The task-local is visible only inside `Future` and its descendants.

use super::State::{
	CurrentRequest,
	Registry,
};

/// Run the dispatch future with the admitted request published to the
/// task-local. `None` (an uncorrelated request) runs the future untouched.
pub async fn Fn<F>(
	Scope:Option<(String, Registry::Type)>,

	Future:F,
) -> F::Output
where
	F: std::future::Future, {
	match Scope {
		Some((ID, Registry)) => {
			CurrentRequest::Const.scope((ID, Registry), Future).await
		},

		None => Future.await,
	}
}
