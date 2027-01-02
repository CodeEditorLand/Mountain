//! # LibraryMountain::IPC::ChannelServer::Registry::Call: dispatches one vanilla channel call to Mountain's handlers

/// Dispatches one vanilla channel call to Mountain's handlers.
///
/// # Errors
///
/// Returns `Unknown channel: <channel>` for an unregistered channel, or the
/// storage/handler error text (e.g. `Unhandled IPC command: ...`).
pub async fn Fn(
	Transport: &dyn RendererTransport,

	Channel: &str,

	Command: &str,

	Arg: &Value,
) -> Result<Reply, String> {
	if Channel == "storage" {
		let Outcome = StorageChannel::Call::Fn(Transport, Command, Arg).await?;

		let Events = match Outcome.Changes.is_empty() {
			true => Vec::new(),

			false => {
				let Changed: Vec<Value> = Outcome
					.Changes
					.iter()
					.filter_map(|(Key, Value)| {
						Value
							.as_ref()
							.map(|Value| serde_json::json!([Key, Value]))
					})
					.collect();

				let Deleted: Vec<String> = Outcome
					.Changes
					.iter()
					.filter_map(|(Key, Value)| {
						Value.is_none().then(|| Key.clone())
					})
					.collect();

				vec![Published {
					Channel: "storage".to_string(),

					Event: "onDidChangeStorage".to_string(),

					Data: serde_json::json!({
						"changed": Changed,
						"deleted": Deleted,
					}),
				}]
			},
		};

		return Ok(Reply { Value: Outcome.Value, Events });
	}

	Ok(Reply::Plain(
		DispatchRendererMethod::Fn(
			Transport,
			Method(Channel, Command)
				.ok_or_else(|| format!("Unknown channel: {}", Channel))?,
			Value::Array(Arguments_Of(Arg)),
			None,
		)
		.await?,
	))
}

use serde_json::Value;

use crate::{
	IPC::ChannelServer::{
		Registry::{
			ArgumentsOf::Fn as Arguments_Of,
			Call::Fn as Call,
			Method::Fn as Method,
			Published::RegistryPublished as Published,
			Reply::RegistryReplyRow as Reply,
		},
		StorageChannel,
	},
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
