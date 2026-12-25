//! # LibraryMountain::Test::RouteSmoke: route smoke gates (R1/R2, R4, R33)
//!
//! ## Contract
//!
//! - `Server_Smoke_R1_R2`: R2 (`Server`) and R1 (`ServerBrowser`, `ServerNode`)
//!   presets validate with `Workbench=Server` / `Compile=Server`; launches the
//!   vanilla server with `ServerManagement::Endpoint::Args::Fn` (the exact R2
//!   flags), waits for health, asserts `GET /` is HTTP 200 and references
//!   `workbench.js` and `workbench.css`, asserts both assets are HTTP 200, and
//!   asserts the server log contains `Extension host agent started`; kills the
//!   server afterwards.
//! - `Static_No_Extension_Host_Smoke_R4`: the `Static` route (and the `Sidecar`
//!   + `ExtensionHost=None` + `Compile=Static` variant) validates, skips Cocoon
//!   (`Spawns_Cocoon == false`), uses the localhost plugin and shims, opens a
//!   window, uses the channel server, and builds the `index.html` / `?folder=`
//!   URLs.
//! - `Headless_Smoke_R33`: the `Headless` route validates as
//!   `Node`/`None`/`CocoonNode`/`WebSocketDirect`/`[ExtensionHost]`, spawns
//!   Cocoon, skips shims, localhost, window and channel server, and neither
//!   launches the server nor loads the embedded protocol.
//! - `Sidecar_Smoke_R3`: the `Sidecar`, `Sky` (R3a) and `Bundled` (R3b) presets
//!   validate as `Tauri`/static-family/`CocoonNode`/`TauriIPC`/
//!   `Static,ExtensionHost`, spawn Cocoon, use shims, localhost, window and the
//!   channel server, build the `index.html` URL, and the Cocoon bootstrap entry
//!   (`Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js`) exists.
//! - `IPC_Smoke_R5`: the `IPC` route validates as `Tauri`/`Bundled`/
//!   `CocoonNode`/`TauriChannel`/`[IPC]`, spawns Cocoon, uses shims, localhost,
//!   window and the R5 channel server, and builds the `index.html` URL.
//! - `Embedded_Minimal_Smoke_R30_R31`: `Embedded` (R30) validates as
//!   `Tauri`/`Embedded`/`CocoonNode`/`TauriIPC`/`Static,ExtensionHost` with the
//!   embedded asset protocol, no localhost plugin, Cocoon, window and channel
//!   server; `Minimal` (R31/R43) validates as `Tauri`/`Embedded`/`None`/
//!   `TauriIPC`/`[Static]` with the embedded asset protocol, no Cocoon, no
//!   localhost plugin and an empty initial URL (Tauri asset target).
//! - `Grove_Smoke_R6_R18`: `Grove` (R6) validates as `Tauri`/`Static`/
//!   `GroveWASM`/`TauriIPC`/`Static,ExtensionHost` (no Cocoon node sidecar,
//!   shims/localhost/window/channel server on, `index.html` URL); `GroveWeb`
//!   (R18) validates as `Browser`/`Bundled`/`GroveWASM`/`WebSocketDirect`/
//!   `Static,ExtensionHost` (no Node sidecar, no localhost, no Tauri window, no
//!   channel server).
//! - `Worker_Smoke_R10`: `Worker` validates as `Tauri`/`Static`/`WebWorker`/
//!   `TauriIPC`/`Static,ExtensionHostWorker` (no Cocoon,
//!   shims/localhost/window/ channel server on, `index.html` URL) and the Rest
//!   tree carries `out/vs/workbench/api/worker/extensionHostWorker.js`.
//! - `Remote_Smoke_R12_R20`: `Remote` validates as `Tauri`/`RemoteWeb`/
//!   `ServerNode`/`ServerWS`/`[Static]` (no local Cocoon, no shims/localhost/
//!   channel server, window on), `Initial_URL_With` prefers `LandRemoteURL`
//!   then the server URL then the localhost fallback, and `serve.js` exists.
//! - `WorkerBrowser_Smoke_R23_R40`: `WorkerBrowser` validates as `Browser`/
//!   `Bundled`/`WebWorker`/`WebSocketDirect`/`Static,ExtensionHostWorker` (no
//!   Cocoon, no localhost, no Tauri window, no channel server).
//! - `HeadlessWorker_Smoke_R34`: `HeadlessWorker` validates as `Node`/`None`/
//!   `WebWorker`/`WebSocketDirect`/`Static,ExtensionHostWorker` (no Cocoon,
//!   shims, localhost, window, channel server, server or embedded branch).
//! - `Electron_Smoke_R7`: `Electron` validates as `Electron`/`Desktop`/
//!   `ServerNode`/`ElectronIPC`/`[Desktop]` (legacy shell: no Cocoon, shims,
//!   localhost, Tauri window or channel server).
//! - `Embedded_Minimal_Smoke_R30_R31` also checks `tauri.conf.json` keeps
//!   `frontendDist == null`: Maintain supplies the per-host `frontendDist`
//!   through `TauriConfigOverride` (`../Sky/Target` for Tauri/Tauri-Embed, a
//!   URL for Tauri-Server) and does not select `tauri.conf.prod.json`. The
//!   legacy prod config must still declare `frontendDist == "../Sky/Target"`
//!   for any external consumer.
//! - `MUST` fail (never skip) when the Rest tree (`serve.js`) or the Cocoon
//!   bootstrap bundle is missing.
//!
//! ## Limits
//!
//! - `Server_Smoke_R1_R2` requires `node` on PATH and the Rest tree
//!   (`Element/Rest/Target/Microsoft/VSCode/serve.js`); it uses a temporary
//!   server data dir and a free loopback port.
//! - `Static_No_Extension_Host_Smoke_R4` does not require a built Sky Target
//!   tree; it gates the route decisions and URL contract, not the static asset
//!   bytes (LocalhostPlugin owns the MIME map and serving).
//! - `Headless_Smoke_R33` is a route-decision gate; it does not launch a
//!   headless process.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "RouteSmoke/Server.rs"]
pub mod Server;

#[path = "RouteSmoke/Window.rs"]
pub mod Window;

#[path = "RouteSmoke/Support.rs"]
mod Support;
