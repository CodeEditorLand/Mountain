//! Wire method: `cocoon:extensionHostMessage`.
//! Relays binary extension-host protocol messages from Wind/Sky to Cocoon via
//! gRPC GenericNotification. Fire-and-forget - the extension host protocol is
//! fully async; Mountain does not await a reply.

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
