//! # LibraryMountain::ProcessManagement::ServerManagement: launch the vanilla Node server
//!
//! ## Contract
//!
//! - `Resolve_Serve_Script(ApplicationHandle: &AppHandle) -> Result<PathBuf,
//!   Error_Common::Enum>`: returns the first existing candidate among the Tauri
//!   resource path (`Server/Target/Microsoft/VSCode/serve.js`), the
//!   executable-relative dev paths (including a walk-up from the executable to
//!   the monorepo root probing `Element/Rest/Target/Microsoft/VSCode/serve.js`
//!   and `Rest/Target/Microsoft/VSCode/serve.js`) and the cwd-relative paths
//!   for `Element/Rest/Target/Microsoft/VSCode/serve.js`; refuses a missing
//!   entry with `FileSystemNotFound` naming the tried paths and the build
//!   command.
//! - `Port() -> u16`: `LandServerPort` when set and parseable, else a free
//!   loopback port from `portpicker::pick_unused_port()`.
//! - `Data_Dir(ApplicationHandle: &AppHandle) -> PathBuf`: `LandServerDataDir`
//!   when set, else `<app data dir>/Server`.
//! - `Args(Port: u16, DataDir: &Path) -> Vec<String>`: the vanilla server flags
//!   `--start-server --host 127.0.0.1 --port <p> --without-connection-token
//!   --accept-server-license-terms --server-data-dir <dir>`.
//! - `URL(Port: u16) -> String`: `http://127.0.0.1:<p>/`.
//! - `Wait_Healthy(URL: &str, Timeout: Duration) -> Result<(), String>`: polls
//!   HTTP GET until a 2xx/3xx response or the timeout; refuses with the last
//!   error text.
//! - `Fn(ApplicationHandle: &AppHandle) -> Result<String, Error_Common::Enum>`:
//!   resolves script, Node binary, port and data dir, spawns `node serve.js
//!   --start-server ...` with `cwd` = the script directory and piped IO,
//!   forwards stdout/stderr to `dev_log!`, stores the child in the process
//!   state, waits for health and returns the server URL.
//! - `Stop()`: kills the stored child (shutdown lifecycle).
//! - `MUST` refuse a missing bundle or a failed spawn naming the resolved Node
//!   path and source (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not install extensions, open a tunnel, or handle server restarts.
//! - Health polling treats any 2xx/3xx as healthy; it does not parse the
//!   response body.
//! - The port is chosen before spawn; a concurrent bind failure surfaces as a
//!   health timeout.

use std::{
	path::{Path, PathBuf},
	process::Stdio,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use Common::Error::Common as Error_Common;

use once_cell::sync::Lazy;

use tauri::{
	AppHandle,
	Manager,
	Wry,
	path::{BaseDirectory, PathResolver},
};

use tokio::process::Command;

use crate::{ProcessManagement::NodeResolver, dev_log};

/// Bundled resource path to the server tree's vanilla server entry
/// (`Contents/Resources/Server/Target/Microsoft/VSCode/serve.js`), baked by
/// the build script from the `Tauri-Server` host record
/// (`Build::Host::Server_Entry`). The resource root is `Server/`, not `Rest/`,
/// because `tauri_build` copies resources under `Target/<profile>/` where
/// `Rest` is the executable file.
const ServerServeProbe:&str = env!("LAND_SERVER_ENTRY");

/// Timeout for the server health check in seconds.
const HealthTimeoutSeconds:u64 = 60;

/// Interval between health polls in milliseconds.
const HealthIntervalMilliseconds:u64 = 200;

/// Fallback port when the picker fails.
const FallbackPort:u16 = 8129;

/// Running server state.
#[derive(Default)]
struct ServerState {

	Child:Option<tokio::process::Child>,

	Pid:Option<u32>,

	URL:Option<String>,
}

/// Shared vanilla-server process state.
static ServerState:Lazy<Arc<Mutex<ServerState>>> =
	Lazy::new(|| Arc::new(Mutex::new(ServerState::default())));

/// Candidate `serve.js` paths in probe order (resource, exe-relative, cwd).
pub fn Candidates(ApplicationHandle:Option<&AppHandle>) -> Vec<PathBuf> {

	let mut Candidates:Vec<PathBuf> = Vec::new();

	// 1) Tauri bundled resource:
	//    Resources/Server/Target/Microsoft/VSCode/serve.js
	if let Some(ApplicationHandle) = ApplicationHandle {
		if let Ok(Path) = {
			let Eliminated:PathResolver<Wry> = ApplicationHandle.path().clone();

			Eliminated
		}
		.resolve(ServerServeProbe, BaseDirectory::Resource)

		{
			Candidates.push(Path);
		}
	}

	// 2) Dev tree relative to the executable:
	//    Element/Mountain/Target/<profile>/<bin> ->
	//    Element/Rest/Target/Microsoft/VSCode/serve.js (test binaries live
	//    under Land/Target/<profile>/deps)
	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Candidates.push(
				Dir.join("../../../Rest/Target/Microsoft/VSCode/serve.js"),
			);

			Candidates.push(Dir.join(
				"../../../../Element/Rest/Target/Microsoft/VSCode/serve.js",
			));

			Candidates.push(
				Dir.join(
					"../Resources/Server/Target/Microsoft/VSCode/serve.js",
				),
			);

			// Walk up from the executable (bundle `.app/Contents/MacOS` or
			// `Land/Target/<profile>`) to the monorepo root and probe the
			// Element-relative Rest tree there.
			let mut Ancestor = Some(Dir);

			for _ in 0..10 {
				let Some(At) = Ancestor else {
					break;
				};

				Candidates.push(
					At.join("Element/Rest/Target/Microsoft/VSCode/serve.js"),
				);

				Candidates
					.push(At.join("Rest/Target/Microsoft/VSCode/serve.js"));

				Ancestor = At.parent();
			}
		}
	}

	// 3) Cwd-relative (Land root, Element root or Mountain root).
	if let Ok(Cwd) = std::env::current_dir() {
		Candidates
			.push(Cwd.join("Element/Rest/Target/Microsoft/VSCode/serve.js"));

		Candidates.push(Cwd.join("../Rest/Target/Microsoft/VSCode/serve.js"));

		Candidates.push(Cwd.join("Rest/Target/Microsoft/VSCode/serve.js"));
	}

	Candidates
}

/// Resolves the vanilla server entry script (`serve.js`).
///
/// # Errors
///
/// Returns `FileSystemNotFound` when none of the candidate paths exist.
pub(crate) fn Resolve_Serve_Script(
	ApplicationHandle:&AppHandle,
) -> Result<PathBuf, Error_Common::Enum> {

	let Candidates = Candidates(Some(ApplicationHandle));

	let ScriptPath =
		Candidates.iter().find(|Path| Path.exists()).cloned().ok_or_else(
			|| {
				Error_Common::Enum::FileSystemNotFound(
					format!(
						"Vanilla server entry not found. Tried: {}. Build the Rest tree \
					 (Element/Rest/Target/Microsoft/VSCode/serve.js) before launching \
					 the Server route.",
						Candidates
							.iter()
							.map(|Path| Path.display().to_string())
							.collect::<Vec<_>>()
							.join(", ")
					)
					.into(),
				)
			},
		)?;

	dev_log!(
		"lifecycle",

		"[ServerManagement] Found vanilla server entry at: {}",

		ScriptPath.display()
	);

	Ok(ScriptPath)
}

/// Resolves `serve.js` without a Tauri `AppHandle` (route smoke gates).
///
/// # Errors
///
/// Returns the refusal text naming every tried path.
pub fn Resolve_Serve_Script_Standalone() -> Result<PathBuf, String> {

	let Candidates = Candidates(None);

	Candidates.iter().find(|Path| Path.exists()).cloned().ok_or_else(|| {
		format!(
			"Vanilla server entry not found. Tried: {}. Build the Rest tree \
			 (Element/Rest/Target/Microsoft/VSCode/serve.js) before running the \
			 Server route smoke gate.",
			Candidates
				.iter()
				.map(|Path| Path.display().to_string())
				.collect::<Vec<_>>()
				.join(", ")
		)
	})
}

/// Selects the vanilla server port (`LandServerPort` or a free port).
pub fn Port() -> u16 {

	if let Ok(Text) = std::env::var("LandServerPort") {
		if let Ok(Parsed) = Text.trim().parse::<u16>() {
			if Parsed > 0 {
				return Parsed;
			}
		}
	}

	portpicker::pick_unused_port().unwrap_or(FallbackPort)
}

/// Server data directory (`LandServerDataDir` or `<app data dir>/Server`).
pub fn Data_Dir(ApplicationHandle:&AppHandle) -> PathBuf {

	if let Ok(Text) = std::env::var("LandServerDataDir") {
		if !Text.trim().is_empty() {
			return PathBuf::from(Text);
		}
	}

	ApplicationHandle
		.path()
		.app_data_dir()
		.map(|Dir| Dir.join("Server"))
		.unwrap_or_else(|_| std::env::temp_dir().join("land-server"))
}

/// Vanilla server command-line arguments.
pub fn Args(Port:u16, DataDir:&Path) -> Vec<String> {

	vec![
		"--start-server".to_string(),

		"--host".to_string(),

		"127.0.0.1".to_string(),

		"--port".to_string(),

		Port.to_string(),

		"--without-connection-token".to_string(),

		"--accept-server-license-terms".to_string(),

		"--server-data-dir".to_string(),

		DataDir.display().to_string(),
	]
}

/// Server URL for `Port`.
pub fn URL(Port:u16) -> String { format!("http://127.0.0.1:{}/", Port) }

/// Polls `URL` until a 2xx/3xx response or the timeout.
///
/// # Errors
///
/// Returns the last request error or `health timeout after <n>s` when the
/// server never answers.
pub async fn Wait_Healthy(URL:&str, Timeout:Duration) -> Result<(), String> {

	let Client = reqwest::Client::builder()
		.timeout(Duration::from_millis(1000))
		.build()
		.map_err(|Error| format!("http client: {Error}"))?;

	let Deadline = Instant::now() + Timeout;

	let mut LastError = String::from("no response");

	while Instant::now() < Deadline {
		match Client.get(URL).send().await {
			Ok(Response) => {
				let Status = Response.status();

				if Status.is_success() || Status.is_redirection() {
					return Ok(());
				}

				LastError = format!("status {Status}");
			},

			Err(Error) => {
				LastError = Error.to_string();
			},
		}

		tokio::time::sleep(Duration::from_millis(HealthIntervalMilliseconds))
			.await;
	}

	Err(format!(
		"server health timeout after {}s at {} ({})",

		Timeout.as_secs(),

		URL,

		LastError
	))
}

/// Forwards the server's stdout/stderr lines to the dev log.
fn Forward_IO(Process:&mut tokio::process::Child) {

	use tokio::io::{AsyncBufReadExt, BufReader};

	if let Some(Stdout) = Process.stdout.take() {
		tauri::async_runtime::spawn(async move {
			let mut Lines = BufReader::new(Stdout).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				dev_log!("server", "[Server stdout] {}", Line);
			}
		});
	}

	if let Some(Stderr) = Process.stderr.take() {
		tauri::async_runtime::spawn(async move {
			let mut Lines = BufReader::new(Stderr).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				dev_log!("server", "[Server stderr] {}", Line);
			}
		});
	}
}

/// Launches the vanilla Node server for the `Workbench=Server` route and
/// returns its URL once healthy.
///
/// # Errors
///
/// Returns `FileSystemNotFound` for a missing `serve.js`, and `IPCError` for a
/// spawn failure, data-dir failure or health timeout.
pub(crate) async fn Fn(
	ApplicationHandle:&AppHandle,
) -> Result<String, Error_Common::Enum> {

	let ScriptPath = Resolve_Serve_Script(ApplicationHandle)?;

	let ScriptDir = ScriptPath
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."));

	let ResolvedNodeBinary =
		NodeResolver::ResolveNodeBinary::Fn(ApplicationHandle);

	let Port = Port();

	let DataDir = Data_Dir(ApplicationHandle);

	std::fs::create_dir_all(&DataDir).map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!(
				"Failed to create server data dir {}: {}",

				DataDir.display(),

				Error
			),
		}
	})?;

	let ServerArgs = Args(Port, &DataDir);

	let mut NodeCommand = Command::new(&ResolvedNodeBinary.Path);

	NodeCommand
		.arg(&ScriptPath)
		.args(&ServerArgs)
		.current_dir(&ScriptDir)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

	let mut ChildProcess = NodeCommand.spawn().map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!(
				"Failed to spawn vanilla server with node={} (source={}): {}. \
				 Override with Pick=/absolute/path or install Node.js.",
				ResolvedNodeBinary.Path.display(),

				ResolvedNodeBinary.Source.AsLabel(),

				Error
			),
		}
	})?;

	let Pid = ChildProcess.id();

	Forward_IO(&mut ChildProcess);

	let ServerURL = URL(Port);

	{
		let mut State = ServerState.lock().expect("server state lock");

		State.Child = Some(ChildProcess);

		State.Pid = Pid;

		State.URL = Some(ServerURL.clone());
	}

	dev_log!(
		"lifecycle",

		"[ServerManagement] Spawned vanilla server pid={:?} port={} url={}",

		Pid,

		Port,

		ServerURL
	);

	if let Err(Cause) =
		Wait_Healthy(&ServerURL, Duration::from_secs(HealthTimeoutSeconds))
			.await
	{
		Stop();

		return Err(Error_Common::Enum::IPCError {
			Description:format!(
				"Vanilla server failed health check: {}",

				Cause
			),
		});
	}

	dev_log!(
		"lifecycle",

		"[ServerManagement] Vanilla server healthy at {}",

		ServerURL
	);

	Ok(ServerURL)
}

/// Kills the stored vanilla server child, if any.
pub fn Stop() {

	let Ok(mut State) = ServerState.lock() else {
		return;
	};

	if let Some(Child) = State.Child.as_mut() {
		if let Err(Error) = Child.start_kill() {
			dev_log!(
				"lifecycle",

				"warn: [ServerManagement] Failed to kill vanilla server: {}",

				Error
			);
		}
	}

	State.Child = None;

	State.Pid = None;

	State.URL = None;
}

/// Current server PID and URL, when running.
pub fn Status() -> Option<(u32, String)> {

	let State = ServerState.lock().ok()?;

	match (State.Pid, State.URL.as_ref()) {
		(Some(Pid), Some(URL)) => Some((Pid, URL.clone())),

		_ => None,
	}
}
