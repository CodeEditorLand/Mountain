//! # CreateEffectForRequest::SCM::Transport::SkyRequest: SCM Sky UI mirror emit

/// Emits one SCM UI mirror event without waiting for a Sky reply.
///
/// The ext host awaits the SCM main-thread RPCs (`$registerSourceControl`,
/// `$updateSourceControl`, `$updateGroup`, ...). Their authoritative state is
/// Mountain's provider mirror, updated before this helper is called; Sky only
/// mirrors it into the workbench. Blocking the RPC on a Sky round-trip made
/// every SCM registration during startup reject with
/// `Relay:Timeout:ExtHostRPC/MainThreadSCMShape/...:5000ms`: the renderer
/// installs its `sky://scm/*` listeners only after workbench services are
/// ready, which is later than the ext host's eager git activation. Sky replays
/// the SCM state from Mountain once its listeners are installed
/// (`sky:replay-events`), so this live update is best-effort and must not gate
/// the ext-host response.
pub(in super::super) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Channel:&str,

	Payload:Value,
) -> Value {
	// Route through the single renderer emit entry (`EmitOn`) rather than
	// `AppHandle::emit` directly: it installs the renderer transport seam and
	// coalesces high-volume SCM commands over a short bounded window, so a
	// decoration burst becomes a handful of Tauri emits instead of one
	// webview script eval per command.
	match crate::Transport::RendererAdapter::Operations::EmitOn::Fn(
		&Environment.ApplicationHandle,
		Channel,
		Payload,
	) {
		Ok(()) => Value::Null,

		Err(Error) => {
			dev_log!(
				"scm",
				"warn: [SCM] {} emit failed ({:?}); continuing",
				Channel,
				Error
			);

			Value::Null
		},
	}
}

use serde_json::Value;

use crate::dev_log;
