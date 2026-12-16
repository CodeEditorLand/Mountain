//! Wire method: `cocoon:notify`.
//! Fire-and-forget renderer→Cocoon notification bridge for one-way wire
//! methods (`webview.message`, `webview.dispose`, `webview.viewState`, etc.)
//! where the extension doesn't reply. Returns null immediately; the
//! notification dispatches asynchronously avoiding the 30 s request timeout.

use serde_json::Value;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	dev_log!("ipc", "cocoon:notify method={:?}", Arguments.first());

	let MethodOpt =
		Arguments.first().and_then(|V| V.as_str()).map(|S| S.to_string());

	match MethodOpt {
		None => {
			Err("cocoon:notify requires method string in slot 0".to_string())
		},

		Some(Method) => {
			let Payload = (Arguments)
				.get(1)
				.cloned()
				.unwrap_or(::serde_json::Value::Null);

			match crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				Method.clone(),
				Payload,
			)
			.await
			{
				Err(Error) => {
					dev_log!(
						"ipc",
						"warn: [cocoon:notify] {} failed: {:?}",
						Method,
						Error
					);
				},

				Ok(_) => {},
			}

			Ok(Value::Null)
		},
	}
}
