//! # Mountain::Track::SideCarRequest::DispatchSideCarRequest
//!
//! ## What this is
//!
//! Dispatcher for requests originating from Cocoon sidecars via gRPC: routes RPC
//! calls to the effect creation system and executes them through
//! `ApplicationRunTime`; the per-request line logs on `grpc-verbose` only.
//!
//! ## What it refuses
//!
//! - Effect creation failures: logged and returned as the error string; effect
//!   errors propagate.

use std::sync::Arc;

use serde_json::Value;
use tauri::{AppHandle, Runtime};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Fn as CreateEffectForRequest,
	dev_log,
};

/// The primary dispatcher for requests originating from a `Cocoon` sidecar via
/// gRPC. This routes RPC calls to the correct effect-based implementation.
pub async fn DispatchSideCarRequest<R:Runtime>(
	ApplicationHandle:AppHandle<R>,

	RunTime:Arc<ApplicationRunTime>,

	SideCarIdentifier:&str,

	MethodName:String,

	Parameters:Value,
) -> Result<Value, String> {
	// Per-request dispatch line - fires for every FileSystem.ReadFile /
	// FileSystem.Stat / Configuration.Inspect round-trip from Cocoon. The
	// caller-side `[DEV:IPC] invoke:` and `done:` pair already carries the
	// method + timing (when not in the high-frequency skip list), so this
	// line adds nothing at the default log level. Route to `grpc-verbose`.
	dev_log!(
		"grpc-verbose",
		"[Track/SideCarRequest] Dispatching sidecar request from '{}': {}",
		SideCarIdentifier,
		MethodName
	);

	match CreateEffectForRequest(&ApplicationHandle, &MethodName, Parameters) {
		Ok(EffectFn) => EffectFn(RunTime).await,

		Err(Error) => {
			dev_log!(
				"grpc",
				"error: [Track/SideCarRequest] Failed to create effect for \
				 sidecar method '{}': {}",
				MethodName,
				Error
			);

			Err(Error)
		},
	}
}
