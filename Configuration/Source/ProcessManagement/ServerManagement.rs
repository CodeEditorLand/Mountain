//! # LibraryMountain::ProcessManagement::ServerManagement: launch the vanilla Node server
//!
//! ## Contract
//!
//! - `Discovery::ResolveServeScript::Fn(ApplicationHandle: &AppHandle) ->
//!   Result<PathBuf, Error_Common::Enum>`: returns the first existing candidate
//!   among the Tauri resource path (`Server/Target/Microsoft/VSCode/serve.js`),
//!   the executable-relative dev paths (including a walk-up from the executable
//!   to the monorepo root probing
//!   `Element/Rest/Target/Microsoft/VSCode/serve.js` and
//!   `Rest/Target/Microsoft/VSCode/serve.js`) and the cwd-relative paths for
//!   `Element/Rest/Target/Microsoft/VSCode/serve.js`; refuses a missing entry
//!   with `FileSystemNotFound` naming the tried paths and the build command.
//! - `Endpoint::Port::Fn() -> u16`: `LandServerPort` when set and parseable,
//!   else a free loopback port from `portpicker::pick_unused_port()`.
//! - `Endpoint::DataDir::Fn(ApplicationHandle: &AppHandle) -> PathBuf`:
//!   `LandServerDataDir` when set, else `<app data dir>/Server`.
//! - `Endpoint::Args::Fn(Port: u16, DataDir: &Path) -> Vec<String>`: the
//!   vanilla server flags `--start-server --host 127.0.0.1 --port <p>
//!   --without-connection-token --accept-server-license-terms --server-data-dir
//!   <dir>`.
//! - `Endpoint::URL::Fn(Port: u16) -> String`: `http://127.0.0.1:<p>/`.
//! - `Health::WaitHealthy::Fn(URL: &str, Timeout: Duration) -> Result<(),
//!   String>`: polls HTTP GET until a 2xx/3xx response or the timeout; refuses
//!   with the last error text.
//! - `Lifecycle::Fn::Fn(ApplicationHandle: &AppHandle) -> Result<String,
//!   Error_Common::Enum>`: resolves script, Node binary, port and data dir,
//!   launches `node serve.js --start-server ...` with `cwd` = the script
//!   directory through `Hosted::Platform::Process::Supervisor` with a
//!   declarative child specification (owned lease, HTTP readiness probe,
//!   correlated `[Server stdout]` / `[Server stderr]` log sink), stores the
//!   supervisor handle in the process state, waits for readiness and returns
//!   the server URL.
//! - `Lifecycle::Stop::Fn()`: asks the supervisor to stop the `"server"` child
//!   (shutdown lifecycle).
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
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Serve-script discovery and bundled entry probing.
pub mod Discovery;

/// Server command-line, data-directory, port and URL values.
pub mod Endpoint;

/// Health polling and its timing constants.
pub mod Health;

/// Server process launch, state and shutdown.
pub mod Lifecycle;
