//! # Mountain::Test::RouteSmoke: route smoke gates (R1/R2, R4, R33)
//!
//! ## Contract
//!
//! - `Server_Smoke_R1_R2`: R2 (`Server`) and R1 (`ServerBrowser`, `ServerNode`)
//!   presets validate with `Workbench=Server` / `Compile=Server`; launches the
//!   vanilla server with `ServerManagement::Args` (the exact R2 flags), waits
//!   for health, asserts `GET /` is HTTP 200 and references `workbench.js` and
//!   `workbench.css`, asserts both assets are HTTP 200, and asserts the server
//!   log contains `Extension host agent started`; kills the server afterwards.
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
//! - `Ipc_Smoke_R5`: the `Ipc` route validates as `Tauri`/`Bundled`/
//!   `CocoonNode`/`TauriChannel`/`[IPC]`, spawns Cocoon, uses shims, localhost,
//!   window and the R5 channel server, and builds the `index.html` URL.
//! - `Embedded_Minimal_Smoke_R30_R31`: `Embedded` (R30) validates as
//!   `Tauri`/`Embedded`/`CocoonNode`/`TauriIPC`/`Static,ExtensionHost` with the
//!   embedded asset protocol, no localhost plugin, Cocoon, window and channel
//!   server; `Minimal` (R31/R43) validates as `Tauri`/`Embedded`/`None`/
//!   `TauriIPC`/`[Static]` with the embedded asset protocol, no Cocoon, no
//!   localhost plugin and an empty initial URL (Tauri asset target).
//! - `Grove_Smoke_R6_R18`: `Grove` (R6) validates as `Tauri`/`Static`/
//!   `GroveWasm`/`TauriIPC`/`Static,ExtensionHost` (no Cocoon node sidecar,
//!   shims/localhost/window/channel server on, `index.html` URL); `GroveWeb`
//!   (R18) validates as `Browser`/`Bundled`/`GroveWasm`/`WebSocketDirect`/
//!   `Static,ExtensionHost` (no Node sidecar, no localhost, no Tauri window, no
//!   channel server).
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

use std::{
	io::{BufRead, BufReader},
	process::{Child, Command, Stdio},
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use Mountain::{
	ProcessManagement::ServerManagement,
	Route::{
		self,
		ExtensionHost,
		From_Pairs,
		Shell,
		Transport,
		Validate,
		Workbench,
	},
};

/// Kills the spawned server on drop so a failed assertion never leaks it.
struct Child_Guard(Option<Child>);

impl Drop for Child_Guard {
	fn drop(&mut self) {
		if let Some(mut Child) = self.0.take() {
			let _ = Child.kill();

			let _ = Child.wait();
		}
	}
}

#[test]
fn Server_Smoke_R1_R2() {
	for Name in ["Server", "ServerBrowser", "ServerNode"] {
		let Route =
			Route::Preset(Name).unwrap_or_else(|| panic!("preset {Name}"));

		assert_eq!(Validate(&Route), Ok(()), "{Name} must validate");

		assert_eq!(Route.Workbench, Workbench::Enum::Server, "{Name}");

		assert!(Route::Server_Branch(&Route), "{Name}");

		assert_eq!(Route.Compile, vec!["Server".to_string()], "{Name}");

		assert!(!Route::Spawns_Cocoon(&Route), "{Name}");
	}

	assert!(
		!Route::Opens_Window(&Route::Preset("ServerNode").expect("ServerNode")),
		"pure Node shell must not open a Tauri window"
	);

	let Script = ServerManagement::Resolve_Serve_Script_Standalone()
		.expect("serve.js must exist for the R1/R2 smoke gate");

	let Port = portpicker::pick_unused_port().expect("free loopback port");

	let Data_Dir = std::env::temp_dir()
		.join(format!("land-route-smoke-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Data_Dir);

	std::fs::create_dir_all(&Data_Dir).expect("create server data dir");

	let Args = ServerManagement::Args(Port, &Data_Dir);

	let Url = ServerManagement::URL(Port);

	let Script_Dir = Script.parent().expect("serve.js parent").to_path_buf();

	let Log:Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

	let mut Child = Command::new("node")
		.arg(&Script)
		.args(&Args)
		.current_dir(&Script_Dir)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.expect("spawn node serve.js");

	for Pipe in [
		Box::new(Child.stdout.take().expect("stdout"))
			as Box<dyn std::io::Read + Send>,
		Box::new(Child.stderr.take().expect("stderr"))
			as Box<dyn std::io::Read + Send>,
	] {
		let Log = Log.clone();

		std::thread::spawn(move || {
			for Line in BufReader::new(Pipe).lines().map_while(Result::ok) {
				Log.lock().expect("log lock").push(Line);
			}
		});
	}

	let _Guard = Child_Guard(Some(Child));

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime
		.block_on(ServerManagement::Wait_Healthy(&Url, Duration::from_secs(60)))
		.expect("vanilla server must become healthy");

	Runtime.block_on(async {
		let Client = reqwest::Client::new();

		let Root = Client.get(&Url).send().await.expect("GET / must answer");

		assert_eq!(Root.status().as_u16(), 200, "GET / status");

		let Body = Root.text().await.expect("GET / body");

		assert!(
			Body.contains("workbench.js"),
			"GET / html must reference workbench.js"
		);

		assert!(
			Body.contains("workbench.css"),
			"GET / html must reference workbench.css"
		);

		for Path in [
			"/static/out/vs/code/browser/workbench/workbench.js",
			"/static/out/vs/code/browser/workbench/workbench.css",
		] {
			let Response = Client
				.get(format!("{}{}", Url.trim_end_matches('/'), Path))
				.send()
				.await
				.unwrap_or_else(|Error| panic!("GET {Path}: {Error}"));

			assert_eq!(Response.status().as_u16(), 200, "GET {Path} status");
		}
	});

	let Deadline = Instant::now() + Duration::from_secs(30);

	let mut Started = false;

	while Instant::now() < Deadline {
		if Log
			.lock()
			.expect("log lock")
			.iter()
			.any(|Line| Line.contains("Extension host agent started"))
		{
			Started = true;

			break;
		}

		std::thread::sleep(Duration::from_millis(200));
	}

	let Log_Text = Log.lock().expect("log lock").join("\n");

	assert!(
		Started,
		"server log must contain 'Extension host agent started'; log:\n{Log_Text}"
	);

	drop(_Guard);

	let _ = std::fs::remove_dir_all(&Data_Dir);
}

#[test]
fn Static_No_Extension_Host_Smoke_R4() {
	let Route = From_Pairs(&[("LandRoute", "Static")]).expect("static route");

	assert_eq!(Validate(&Route), Ok(()));

	assert_eq!(Route.Shell, Shell::Enum::Tauri);

	assert_eq!(Route.Workbench, Workbench::Enum::Static);

	assert_eq!(Route.ExtensionHost, ExtensionHost::Enum::None);

	assert_eq!(Route.Transport, Transport::Enum::TauriIPC);

	assert_eq!(Route.Compile, vec!["Static".to_string()]);

	assert!(!Route::Spawns_Cocoon(&Route), "R4 must not spawn Cocoon");

	assert!(Route::Uses_Shims(&Route));

	assert!(Route::Uses_Localhost(&Route));

	assert!(Route::Opens_Window(&Route));

	assert!(Route::Uses_Channel_Server(&Route));

	assert!(!Route::Server_Branch(&Route));

	assert!(!Route::Embedded_Branch(&Route));

	assert_eq!(
		Route::Initial_URL(&Route, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);

	assert_eq!(
		Route::Initial_URL(
			&Route,
			"http://localhost:4000",
			"",
			"folder=%2Ftmp"
		),
		"http://localhost:4000/?folder=%2Ftmp"
	);

	// R4 is also reachable as Sidecar with ExtensionHost=None.
	let Variant = From_Pairs(&[
		("LandRoute", "Sidecar"),
		("LandExtensionHost", "None"),
		("LandCompile", "Static"),
	])
	.expect("sidecar no-ext-host variant");

	assert_eq!(Validate(&Variant), Ok(()));

	assert!(!Route::Spawns_Cocoon(&Variant));

	assert!(Route::Uses_Localhost(&Variant));
}

#[test]
fn Headless_Smoke_R33() {
	let Route =
		From_Pairs(&[("LandRoute", "Headless")]).expect("headless route");

	assert_eq!(Validate(&Route), Ok(()));

	assert_eq!(Route.Shell, Shell::Enum::Node);

	assert_eq!(Route.Workbench, Workbench::Enum::None);

	assert_eq!(Route.ExtensionHost, ExtensionHost::Enum::CocoonNode);

	assert_eq!(Route.Transport, Transport::Enum::WebSocketDirect);

	assert_eq!(Route.Compile, vec!["ExtensionHost".to_string()]);

	assert!(Route::Spawns_Cocoon(&Route), "R33 spawns the extension host");

	assert!(!Route::Uses_Shims(&Route));

	assert!(!Route::Uses_Localhost(&Route));

	assert!(!Route::Opens_Window(&Route));

	assert!(!Route::Uses_Channel_Server(&Route));

	assert!(!Route::Server_Branch(&Route));

	assert!(!Route::Embedded_Branch(&Route));
}

/// Finds the Cocoon sidecar bootstrap entry (`Main.js`).
fn Cocoon_Bootstrap_Paths() -> Vec<std::path::PathBuf> {
	let mut Candidates = Vec::new();

	if let Ok(Cwd) = std::env::current_dir() {
		Candidates.push(
			Cwd.join(
				"../Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
			),
		);

		Candidates.push(Cwd.join(
			"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
		));
	}

	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Candidates.push(Dir.join(
				"../../../../Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
			));
		}
	}

	Candidates
}

#[test]
fn Sidecar_Smoke_R3() {
	for (Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::Static),
		("Sky", Workbench::Enum::Sky),
		("Bundled", Workbench::Enum::Bundled),
	] {
		let Route =
			Route::Preset(Name).unwrap_or_else(|| panic!("preset {Name}"));

		assert_eq!(Validate(&Route), Ok(()), "{Name} must validate");

		assert_eq!(Route.Shell, Shell::Enum::Tauri, "{Name}");

		assert_eq!(Route.Workbench, Workbench_Value, "{Name}");

		assert_eq!(
			Route.ExtensionHost,
			ExtensionHost::Enum::CocoonNode,
			"{Name}"
		);

		assert_eq!(Route.Transport, Transport::Enum::TauriIPC, "{Name}");

		assert_eq!(
			Route.Compile,
			vec!["Static".to_string(), "ExtensionHost".to_string()],
			"{Name}"
		);

		assert!(Route::Spawns_Cocoon(&Route), "{Name} must spawn Cocoon");

		assert!(Route::Uses_Shims(&Route), "{Name}");

		assert!(Route::Uses_Localhost(&Route), "{Name}");

		assert!(Route::Opens_Window(&Route), "{Name}");

		// Sky keeps the legacy TauriMainProcessService bridge; the vanilla
		// TauriIPC workbench routes (Sidecar/Bundled) use the R5 channel
		// server.
		if Workbench_Value == Workbench::Enum::Sky {
			assert!(!Route::Uses_Channel_Server(&Route), "{Name}");
		} else {
			assert!(Route::Uses_Channel_Server(&Route), "{Name}");
		}

		assert!(!Route::Server_Branch(&Route), "{Name}");

		assert!(!Route::Embedded_Branch(&Route), "{Name}");

		assert_eq!(
			Route::Initial_URL(&Route, "http://localhost:4000", "", ""),
			"http://localhost:4000/index.html",
			"{Name}"
		);
	}

	let Candidates = Cocoon_Bootstrap_Paths();

	assert!(
		Candidates.iter().any(|Path| Path.exists()),
		"Cocoon bootstrap entry not found. Tried: {}. Build the Cocoon sidecar \
		 before running the R3 smoke gate.",
		Candidates
			.iter()
			.map(|Path| Path.display().to_string())
			.collect::<Vec<_>>()
			.join(", ")
	);
}

#[test]
fn Ipc_Smoke_R5() {
	let Route = From_Pairs(&[("LandRoute", "Ipc")]).expect("ipc route");

	assert_eq!(Validate(&Route), Ok(()));

	assert_eq!(Route.Shell, Shell::Enum::Tauri);

	assert_eq!(Route.Workbench, Workbench::Enum::Bundled);

	assert_eq!(Route.ExtensionHost, ExtensionHost::Enum::CocoonNode);

	assert_eq!(Route.Transport, Transport::Enum::TauriChannel);

	assert_eq!(Route.Compile, vec!["IPC".to_string()]);

	assert!(Route::Spawns_Cocoon(&Route));

	assert!(Route::Uses_Shims(&Route));

	assert!(Route::Uses_Localhost(&Route));

	assert!(Route::Opens_Window(&Route));

	assert!(Route::Uses_Channel_Server(&Route));

	assert!(!Route::Server_Branch(&Route));

	assert!(!Route::Embedded_Branch(&Route));

	assert_eq!(
		Route::Initial_URL(&Route, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);
}

#[test]
fn Embedded_Minimal_Smoke_R30_R31() {
	let Embedded =
		From_Pairs(&[("LandRoute", "Embedded")]).expect("embedded route");

	assert_eq!(Validate(&Embedded), Ok(()));

	assert_eq!(Embedded.Shell, Shell::Enum::Tauri);

	assert_eq!(Embedded.Workbench, Workbench::Enum::Embedded);

	assert_eq!(Embedded.ExtensionHost, ExtensionHost::Enum::CocoonNode);

	assert_eq!(Embedded.Transport, Transport::Enum::TauriIPC);

	assert_eq!(
		Embedded.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert!(Route::Embedded_Branch(&Embedded));

	assert!(Route::Spawns_Cocoon(&Embedded));

	assert!(Route::Opens_Window(&Embedded));

	assert!(Route::Uses_Channel_Server(&Embedded));

	assert!(!Route::Uses_Localhost(&Embedded), "R30 loads Tauri assets");

	assert!(!Route::Server_Branch(&Embedded));

	assert_eq!(
		Route::Initial_URL(&Embedded, "http://localhost:4000", "", ""),
		"",
		"R30 uses WebviewUrl::App"
	);

	let Minimal =
		From_Pairs(&[("LandRoute", "Minimal")]).expect("minimal route");

	assert_eq!(Validate(&Minimal), Ok(()));

	assert_eq!(Minimal.Shell, Shell::Enum::Tauri);

	assert_eq!(Minimal.Workbench, Workbench::Enum::Embedded);

	assert_eq!(Minimal.ExtensionHost, ExtensionHost::Enum::None);

	assert_eq!(Minimal.Transport, Transport::Enum::TauriIPC);

	assert_eq!(Minimal.Compile, vec!["Static".to_string()]);

	assert!(Route::Embedded_Branch(&Minimal));

	assert!(!Route::Spawns_Cocoon(&Minimal), "R31 has no extension host");

	assert!(Route::Opens_Window(&Minimal));

	assert!(Route::Uses_Channel_Server(&Minimal));

	assert!(!Route::Uses_Localhost(&Minimal));

	assert!(!Route::Server_Branch(&Minimal));

	assert_eq!(
		Route::Initial_URL(&Minimal, "http://localhost:4000", "", ""),
		""
	);
}

#[test]
fn Grove_Smoke_R6_R18() {
	let R6 = From_Pairs(&[("LandRoute", "Grove")]).expect("grove route");

	assert_eq!(Validate(&R6), Ok(()));

	assert_eq!(R6.Shell, Shell::Enum::Tauri);

	assert_eq!(R6.Workbench, Workbench::Enum::Static);

	assert_eq!(R6.ExtensionHost, ExtensionHost::Enum::GroveWasm);

	assert_eq!(R6.Transport, Transport::Enum::TauriIPC);

	assert_eq!(
		R6.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert!(
		!Route::Spawns_Cocoon(&R6),
		"R6 uses the Grove WASM host, not the Cocoon node sidecar"
	);

	assert!(Route::Uses_Shims(&R6));

	assert!(Route::Uses_Localhost(&R6));

	assert!(Route::Opens_Window(&R6));

	assert!(Route::Uses_Channel_Server(&R6));

	assert_eq!(
		Route::Initial_URL(&R6, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);

	let R18 =
		From_Pairs(&[("LandRoute", "GroveWeb")]).expect("grove web route");

	assert_eq!(Validate(&R18), Ok(()));

	assert_eq!(R18.Shell, Shell::Enum::Browser);

	assert_eq!(R18.Workbench, Workbench::Enum::Bundled);

	assert_eq!(R18.ExtensionHost, ExtensionHost::Enum::GroveWasm);

	assert_eq!(R18.Transport, Transport::Enum::WebSocketDirect);

	assert_eq!(
		R18.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert!(!Route::Spawns_Cocoon(&R18), "R18 has no Node sidecar");

	assert!(!Route::Uses_Localhost(&R18));

	assert!(
		!Route::Opens_Window(&R18),
		"Browser shell never builds a Tauri window"
	);

	assert!(!Route::Uses_Channel_Server(&R18));
}
