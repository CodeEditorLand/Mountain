
use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;

use crate::IPC::ChannelServer::Registry::Published::Struct as Published;

use crate::IPC::ChannelServer::Registry::Reply::Struct as Reply;

use crate::IPC::ChannelServer::Registry::Method::Fn as Method;

use crate::IPC::ChannelServer::Registry::ArgumentsOf::Fn as Arguments_Of;

use crate::IPC::ChannelServer::Registry::Call::Fn as Call;


/// Dispatches one vanilla channel call to Mountain's handlers.
///
/// # Errors
///
/// Returns `Unknown channel: <channel>` for an unregistered channel, or the
/// storage/handler error text (e.g. `Unhandled IPC command: ...`).
pub async fn Fn(
	Transport:&dyn RendererTransport,

	Channel:&str,

	Command:&str,

	Arg:&Value,
) -> Result<Reply, String> {
	if Channel == "storage" {
		let Outcome = StorageChannel::Call::Fn(Transport, Command, Arg).await?;

		let Events = match Outcome.Changes.is_empty() {
			true => Vec::new(),

			false => {
				let Changed:Vec<Value> = Outcome
					.Changes
					.iter()
					.filter_map(|(Key, Value)| {
						Value
							.as_ref()
							.map(|Value| serde_json::json!([Key, Value]))
					})
					.collect();

				let Deleted:Vec<String> = Outcome
					.Changes
					.iter()
					.filter_map(|(Key, Value)| {
						Value.is_none().then(|| Key.clone())
					})
					.collect();

				vec![Published {
					Channel:"storage".to_string(),

					Event:"onDidChangeStorage".to_string(),

					Data:serde_json::json!({
						"changed": Changed,
						"deleted": Deleted,
					}),
				}]
			},
		};

		return Ok(Reply { Value:Outcome.Value, Events });
	}

	let IPC_Method = Method(Channel, Command)
		.ok_or_else(|| format!("Unknown channel: {}", Channel))?;

	Ok(Reply::Plain(
	DispatchRendererMethod::Fn(
			Transport,
			IPC_Method,
			Value::Array(Arguments_Of(Arg)),
			None,
		)
		.await?,
	))
}
