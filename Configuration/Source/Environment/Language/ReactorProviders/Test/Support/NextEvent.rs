//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Support::NextEvent: Next_Event

/// Await the next broadcast completion event within a generous deadline.
pub async fn Fn(
	receiver: &mut broadcast::Receiver<CompletionEvent>,
) -> CompletionEvent {
	tokio::time::timeout(Duration::from_secs(5), receiver.recv())
		.await
		.expect("completion event within deadline")
		.expect("completion channel still open")
}

use std::time::Duration;

use tokio::sync::broadcast;

use crate::Environment::Language::ReactorProviders::Proactor::Event::CompletionEvent;
