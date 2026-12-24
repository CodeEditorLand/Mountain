//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ForwardToCocoon: forward an IPC command to Cocoon
//!
/// Forwards an IPC command and arguments to Cocoon's gRPC endpoint, answering
/// `null` when Cocoon is disconnected or the request fails.
macro_rules! forward_to_cocoon {
	($tag:literal, $command:ident, $Arguments:ident) => {{
		dev_log!("ipc", "{}: {} (→ Cocoon)", $tag, $command);

		let Payload = Utilities::Wire::CocoonPayload::Fn($Arguments);

		// Non-blocking check - `IsClientConnected` is a cheap read of the
		// shared connection-pool map (no RPC). When Cocoon is gone we
		// return the fallback immediately instead of paying the old
		// 3-second WaitForClientConnection that serialized boot-time RPC
		// and left dead-channel SendRequest running against a disconnected
		// endpoint.
		if crate::Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
			Ok(crate::Vine::Client::Dispatch::SendRequest::Fn(
				"cocoon-main",
				$command.to_string(),
				Payload,
				10_000,
			)
			.await
			.unwrap_or(Value::Null))
		} else {
			dev_log!(
				"ipc",
				"{}: Cocoon disconnected - returning Null fallback",
				$tag
			);

			Discard::Ack::Fn(Reason::New("CocoonDisconnected"))
		}
	}};
}
