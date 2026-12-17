//! # Mountain::IPC::WindServiceHandlers::Cocoon::ExtensionHostMessage
//!
//! ## What this is
//!
//! Wire method `cocoon:extensionHostMessage`: relays binary extension-host
//! protocol messages from Wind/Sky to Cocoon via gRPC `GenericNotification` as
//! fire-and-forget (the protocol is fully async; no reply is awaited).
//!
//! ## What it refuses
//!
//! - Nothing locally: forwarding runs on a spawned task and failures are
//!   logged; always returns `null`.

use serde_json::Value;
use tauri::AppHandle;

pub async fn Fn(
	_ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ByteCount = M!(Arguments
		|> First
		|> Child("data")
		|> Listed
		|> Map(|A| A.len())
		|> Default);

	dev_log!("exthost", "cocoon:extensionHostMessage bytes={}", ByteCount);

	let Payload = M!(Arguments |> Key(0) |> Clone |> Null);

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"extensionHostMessage".to_string(),
			Payload,
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"exthost",
					"cocoon:extensionHostMessage forward failed: {}",
					Error
				);
			},

			Ok(_) => {},
		}
	});

	Ok(Value::Null)
}
