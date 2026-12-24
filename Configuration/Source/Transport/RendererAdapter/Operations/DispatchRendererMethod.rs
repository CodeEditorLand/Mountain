//! # LibraryMountain::Transport::RendererAdapter::Operations::DispatchRendererMethod: central dispatch
//!
//! ## Contract
//!
//! - `Fn(Transport, Method, Params, CorrelationID) -> Result<Value, String>`:
//!   the one renderer dispatch path. Array params pass through, other values
//!   wrap in a one-element array, and the call is executed by
//!   `DispatchMatch::Invoke::MountainIpcInvoke::Fn` on the transport's handle.
//!
//! ## Limits
//!
//! - Returns an error when `Params` is not a valid array, when the transport
//!   has no application handle, or when the delegated handler fails.

use serde_json::Value;

use super::super::Contract::RendererTransport;

/// Central renderer dispatch path shared by `MountainIPCInvoke`, the channel
/// server and the future `RendererService::Call`.
///
/// # Errors
///
/// Returns an error when `Params` is not a valid array, when the transport has
/// no application handle, or when the delegated handler fails.
pub async fn Fn(
	Transport:&dyn RendererTransport::Trait,

	Method:String,

	Params:Value,

	CorrelationID:Option<String>,
) -> Result<Value, String> {
	let Arguments:Vec<Value> = if Params.is_array() {
		M!(serde_json::from_value(Params) |> Context("Invalid params array"))?
	} else {
		vec![Params]
	};

	let Handle = Transport.Application_Handle().ok_or_else(|| {
		"Renderer transport has no application handle".to_string()
	})?;

	crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIpcInvoke::Fn(
		Handle,
		Method,
		Arguments,
		CorrelationID,
	)
	.await
}
