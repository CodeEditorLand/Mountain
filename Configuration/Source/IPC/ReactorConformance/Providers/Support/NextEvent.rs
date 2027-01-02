//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::NextEvent: completion broadcast event wait
//!
//! ## Contract
//!
//! - `Fn(Receiver)` awaits the next completion event from the broadcast
//!   receiver within a five-second deadline.
//!
//! ## Limits
//!
//! - A timeout or a closed broadcast channel panics; a lagging receiver is
//!   not handled specially.

/// Awaits the next broadcast completion event within a generous deadline.
pub async fn Fn(
	Receiver: &mut broadcast::Receiver<CompletionEvent>,
) -> CompletionEvent {
	tokio::time::timeout(Duration::from_secs(5), Receiver.recv())
		.await
		.expect("completion event within deadline")
		.expect("completion channel still open")
}

use std::time::Duration;

use tokio::sync::broadcast;

use crate::Environment::Language::ReactorProviders::Proactor::Event::CompletionEvent;
