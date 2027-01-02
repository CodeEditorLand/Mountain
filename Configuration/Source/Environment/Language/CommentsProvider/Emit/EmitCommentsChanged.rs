//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::EmitCommentsChanged: emits one `sky://comments/threads-changed` snapshot so Sky can mirror comment state instead of leaving it Mountain-only

/// Emits one `sky://comments/threads-changed` snapshot so Sky can mirror
/// comment state instead of leaving it Mountain-only. Shared with
/// `MainThreadServices` so the trait and MainThread streams stay identical.
pub fn Fn(
	Environment: &MountainEnvironment,

	Action: &str,

	ControllerHandle: &str,

	ThreadHandle: &str,

	Thread: Option<Value>,
) {
	let mut Payload = json!({
		"action": Action,
		"controllerHandle": ControllerHandle,
		"threadHandle": ThreadHandle,
	});

	if let Some(Thread) = Thread {
		if let Some(Object) = Payload.as_object_mut() {
			Object.insert("thread".to_string(), Thread);
		}
	}

	// `sky://comments/threads-changed` is a Tauri renderer event for Sky, not
	// a Cocoon protocol wire: there is no protocol descriptor or best-effort
	// sidecar lane for it, so it stays on the direct `emit` path. A failed emit
	// is logged instead of silently discarded.
	if let Err(Error) = Environment
		.ApplicationHandle
		.emit("sky://comments/threads-changed", Payload)
	{
		crate::dev_log!(
			"comments",
			"warn: [CommentsProvider] sky://comments/threads-changed emit \
			 failed for action '{}' thread '{}': {}",
			Action,
			ThreadHandle,
			Error
		);
	}
}

use std::sync::Arc;

use Common::{Comments, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
