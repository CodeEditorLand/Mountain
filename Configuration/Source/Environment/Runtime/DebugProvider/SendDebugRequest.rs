//! # LibraryMountain::Environment::Runtime::DebugProvider::SendDebugRequest: reverse request sender

/// Sends one `ExtHostDebugService$*` or `ExtHostDebug$*` reverse request to
/// the owning sidecar and awaits the reply.
///
/// `ReactorProviders` classification: every wire the debug provider sends is a
/// manifest request on a derived protocol (`ExtHostDebugService` or
/// `ExtHostDebug`), so under `ReactorProviders` the request is admitted by the
/// shared protocol proactor through `Protocols::Sidecar_Request` with the
/// existing direct `SendRequest` as the invoker, the caller's sidecar, the
/// same timeout and the same arguments. A transport failure keeps the direct
/// `IPCError` text. With the feature off the original
/// `SendRequestToSideCar` call is unchanged.
pub(crate) async fn Fn(
	IPCProvider:&Arc<dyn IPC::Provider::IPCProviderTrait>,

	Sidecar:&str,

	Wire:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, Error_Common::ErrorCommon> {

	#[cfg(feature = "ReactorProviders")]
	{
		let _ = IPCProvider;

		crate::Environment::Language::ReactorProviders::Protocols::Sidecar_Request(
			Sidecar, Wire, Parameters, Timeout,
		)
		.await
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		IPCProvider
			.SendRequestToSideCar(
				Sidecar.to_string(),

				Wire.to_string(),

				Parameters,

				Timeout,
			)
			.await
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::Provider::IPCProviderTrait as _,
};

use serde_json::Value;
