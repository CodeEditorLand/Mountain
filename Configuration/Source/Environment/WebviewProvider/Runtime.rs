//! # LibraryMountain::Environment::WebviewProvider::Runtime: panel runtime state
//!
//! ## Contract
//!
//! - `EnsureRuntime(<Environment>, <Handle>)`: creates the default
//!   `WebviewRuntime` entry for a newly created panel with `CreatedAtMs` set.
//! - `StartVisibilityMonitor(<Environment>, <Handle>, <Window>)`: polls the
//!   window's visibility every 500 ms, records visibility transitions and
//!   paused duration in the panel's `WebviewRuntime`, and evaluates
//!   `PauseScript`/`ResumeScript` in the content script on each transition.
//! - `AbortVisibilityMonitor(<Environment>, <Handle>)`: aborts the monitor task
//!   stored in the runtime entry, if any.
//! - `PauseScript()` / `ResumeScript()` / `OfflineScript(<Offline>)`: the
//!   content-script events (`land:webview-pause`, `land:webview-resume`,
//!   `land:webview-offline` with `{ offline }`) the panel dispatches.
//! - `IsValidProtocolScheme(<Scheme>) -> bool`: accepts a lowercase RFC 3986
//!   scheme (`[a-z][a-z0-9+.-]*`, at most 32 bytes) that is not one of the
//!   reserved transport schemes (`http`, `https`, `tauri`, `asset`, `ipc`,
//!   `data`, `blob`, `about`, `file`).
//! - `IsNavigationAllowed(<Webviews>, <Handle>, <Url>) -> bool`: allows
//!   `tauri`, `asset`, `ipc`, `data`, `blob` and `about`; allows `http`/`https`
//!   only for loopback hosts; allows any other scheme registered in the panel's
//!   `CustomProtocols`; denies everything else.
//! - `RuntimeSnapshot(<WebviewRuntime>) -> Value`: serialises the runtime state
//!   for `GetWebviewRuntime` with camelCase keys.
//! - `NowMilliseconds() -> u64`: wall clock in unix milliseconds.
//! - Refuses a non-loopback `http`/`https` navigation and an unregistered
//!   custom scheme by returning `false` (mechanism: `match` on the URL scheme).
//!
//! ## Limits
//!
//! - Visibility polling is a 500 ms poll, not a native window event; a
//!   transition shorter than one interval can be missed.
//! - Pause/resume/offline are content-script events only: the host does not
//!   suspend the web process, throttle timers, or block network requests.
//! - Custom protocols are navigation-policy entries only. Tauri registers URI
//!   scheme handlers on the app `Builder` before windows exist, so a panel
//!   cannot install a new protocol handler at runtime; `GetWebviewRuntime`
//!   reports the registered schemes and the navigation policy enforces them.
//! - No CPU/memory sampling: Tauri 2.13 exposes no per-webview resource
//!   counters, so performance is activity/visibility counters only.

use serde_json::{Value, json};

use super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Webviews::{
		WebviewRuntime,
		WebviewState,
	},
	dev_log,
};

/// Current wall-clock time in unix milliseconds, saturating at 0.
pub(super) fn NowMilliseconds() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Content-script event evaluated when a hidden panel is paused.
pub(super) fn PauseScript() -> &'static str {
	"window.__LAND_WEBVIEW_PAUSED__ = true; window.dispatchEvent(new \
	 CustomEvent('land:webview-pause')); true"
}

/// Content-script event evaluated when a panel becomes visible again.
pub(super) fn ResumeScript() -> &'static str {
	"window.__LAND_WEBVIEW_PAUSED__ = false; window.dispatchEvent(new \
	 CustomEvent('land:webview-resume')); true"
}

/// Content-script event evaluated when offline mode changes.
pub(super) fn OfflineScript(Offline:bool) -> String {
	format!(
		"window.__LAND_WEBVIEW_OFFLINE__ = {}; window.dispatchEvent(new \
		 CustomEvent('land:webview-offline', {{ detail: {{ offline: {} }} }})); \
		 true",
		Offline, Offline
	)
}

/// Returns whether `Scheme` is a valid, non-reserved custom protocol scheme.
pub(super) fn IsValidProtocolScheme(Scheme:&str) -> bool {
	if Scheme.is_empty() || Scheme.len() > 32 {
		return false;
	}

	let mut Characters = Scheme.chars();

	match Characters.next() {
		Some(First) if First.is_ascii_lowercase() => {},

		_ => return false,
	}

	if !Characters.all(|Character| {
		Character.is_ascii_lowercase()
			|| Character.is_ascii_digit()
			|| Character == '+'
			|| Character == '-'
			|| Character == '.'
	}) {
		return false;
	}

	!matches!(
		Scheme,
		"http"
			| "https"
			| "tauri"
			| "asset"
			| "ipc"
			| "data"
			| "blob"
			| "about"
			| "file"
	)
}

/// Returns whether `Url` may navigate the panel `Handle`.
pub(super) fn IsNavigationAllowed(
	Webviews:&WebviewState,

	Handle:&str,

	Url:&url::Url,
) -> bool {
	match Url.scheme() {
		"tauri" | "asset" | "ipc" | "data" | "blob" | "about" => true,

		"http" | "https" => {
			match Url.host_str() {
				Some("localhost") | Some("127.0.0.1") | Some("::1") => true,

				_ => false,
			}
		},

		Scheme => {
			Webviews
				.GetRuntime(Handle)
				.map(|Runtime| {
					Runtime
						.CustomProtocols
						.iter()
						.any(|Registered| Registered == Scheme)
				})
				.unwrap_or(false)
		},
	}
}

/// Creates the default runtime entry for a newly created panel.
pub(super) fn EnsureRuntime(env:&MountainEnvironment, Handle:&str) {
	if env.ApplicationState.Feature.Webviews.GetRuntime(Handle).is_some() {
		return;
	}

	let mut Runtime =
		WebviewRuntime { Handle:Handle.to_string(), ..Default::default() };

	Runtime.Performance.CreatedAtMs = NowMilliseconds();

	env.ApplicationState
		.Feature
		.Webviews
		.SetRuntime(Handle.to_string(), Runtime);
}

/// Starts the visibility monitor task for `Handle` and stores its abort handle
/// in the runtime entry.
pub(super) fn StartVisibilityMonitor(
	env:&MountainEnvironment,

	Handle:String,

	Window:tauri::WebviewWindow<tauri::Wry>,
) {
	EnsureRuntime(env, &Handle);

	let Webviews = env.ApplicationState.Feature.Webviews.clone();

	let HandleForTask = Handle.clone();

	let Task = tokio::spawn(async move {
		let mut Interval =
			tokio::time::interval(std::time::Duration::from_millis(500));

		let mut LastVisible = Window.is_visible().unwrap_or(true);

		loop {
			Interval.tick().await;

			let Visible = Window.is_visible().unwrap_or(false);

			if Visible == LastVisible {
				continue;
			}

			LastVisible = Visible;

			let Paused = !Visible;

			let Now = NowMilliseconds();

			let _ = Webviews.UpdateRuntime(&HandleForTask, |Runtime| {
				Runtime.Paused = Paused;

				Runtime.Performance.VisibilityChanges =
					Runtime.Performance.VisibilityChanges.saturating_add(1);

				Runtime.Performance.LastActivityAtMs = Now;

				if Paused {
					Runtime.Performance.PauseStartedAtMs = Now;
				} else if Runtime.Performance.PauseStartedAtMs > 0 {
					Runtime.Performance.PausedDurationMs = Runtime
						.Performance
						.PausedDurationMs
						.saturating_add(Now.saturating_sub(
							Runtime.Performance.PauseStartedAtMs,
						));

					Runtime.Performance.PauseStartedAtMs = 0;
				}
			});

			let Script = if Paused { PauseScript() } else { ResumeScript() };

			if let Err(Error) = Window.eval(Script) {
				dev_log!(
					"extensions",
					"warn: [WebviewProvider] pause/resume eval failed for {}: \
					 {}",
					HandleForTask,
					Error
				);
			}
		}
	});

	let Abort = Task.abort_handle();

	let _ = env.ApplicationState.Feature.Webviews.UpdateRuntime(
		&Handle,
		|Runtime| {
			Runtime.Monitor = Some(Abort);
		},
	);
}

/// Aborts the visibility monitor task for `Handle`, if one is running.
pub(super) fn AbortVisibilityMonitor(env:&MountainEnvironment, Handle:&str) {
	if let Some(Runtime) =
		env.ApplicationState.Feature.Webviews.GetRuntime(Handle)
	{
		if let Some(Monitor) = Runtime.Monitor {
			Monitor.abort();
		}
	}
}

/// Serialises one runtime entry for `GetWebviewRuntime`.
pub(super) fn RuntimeSnapshot(Runtime:&WebviewRuntime) -> Value {
	json!({
		"cluster": Runtime.Cluster.clone(),
		"customProtocols": Runtime.CustomProtocols.clone(),
		"handle": Runtime.Handle.clone(),
		"offline": Runtime.Offline,
		"paused": Runtime.Paused,
		"performance": {
			"createdAtMs": Runtime.Performance.CreatedAtMs,
			"firstMessageAtMs": Runtime.Performance.FirstMessageAtMs,
			"htmlBytes": Runtime.Performance.HtmlBytes,
			"lastActivityAtMs": Runtime.Performance.LastActivityAtMs,
			"messagesPosted": Runtime.Performance.MessagesPosted,
			"messagesReceived": Runtime.Performance.MessagesReceived,
			"pauseStartedAtMs": Runtime.Performance.PauseStartedAtMs,
			"pausedDurationMs": Runtime.Performance.PausedDurationMs,
			"visibilityChanges": Runtime.Performance.VisibilityChanges,
		},
	})
}
