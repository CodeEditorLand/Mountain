//! # LibraryMountain::Test::RouteSmoke: route smoke gates (R1/R2, R4, R33)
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
//!   legacy prod config, if present, must still declare
//!   `frontendDist == "../Sky/Target"` for any external consumer.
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

use LibraryMountain::{
	ProcessManagement::ServerManagement,
	Route::{
		self,
		ExtensionHost,
		From_Pairs,
		Initial_URL_With,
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

	let URL = ServerManagement::URL(Port);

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
		.block_on(ServerManagement::Wait_Healthy(&URL, Duration::from_secs(60)))
		.expect("vanilla server must become healthy");

	Runtime.block_on(async {
		let Client = reqwest::Client::new();

		let Root = Client.get(&URL).send().await.expect("GET / must answer");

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
			assert_eq!(
				Client
					.get(format!("{}{}", URL.trim_end_matches('/'), Path))
					.send()
					.await
					.unwrap_or_else(|Error| panic!("GET {Path}: {Error}"))
					.status()
					.as_u16(),
				200,
				"GET {Path} status"
			);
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
fn IPC_Smoke_R5() {
	let Route = From_Pairs(&[("LandRoute", "IPC")]).expect("ipc route");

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

	// R30/R31 load the workbench through the Tauri asset protocol; the base
	// `tauri.conf.json` keeps `frontendDist` null because Maintain supplies the
	// per-host value through `TauriConfigOverride` (`../Sky/Target` for the
	// Tauri/Tauri-Embed hosts; a URL for Tauri-Server). Maintain does not select
	// `tauri.conf.prod.json`; it remains a legacy config and must still declare
	// the embedded Sky Target path for any external consumer.
	// Tauri configs are JSON5: strip `//` comment lines before parsing.
	let Parse_Config = |Text:&str| -> serde_json::Value {
		let Stripped:String = Text
			.lines()
			.filter(|Line| !Line.trim_start().starts_with("//"))
			.collect::<Vec<_>>()
			.join("\n");

		serde_json::from_str(&Stripped).expect("tauri config json")
	};

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	assert_eq!(
		Parse_Config(
			&std::fs::read_to_string(Root.join("tauri.conf.prod.json"))
				.expect("tauri.conf.prod.json"),
		)["build"]["frontendDist"],
		serde_json::json!("../Sky/Target"),
		"legacy tauri.conf.prod.json must still point frontendDist at \
		 ../Sky/Target (not selected by Maintain)"
	);

	assert_eq!(
		Parse_Config(
			&std::fs::read_to_string(Root.join("tauri.conf.json"))
				.expect("tauri.conf.json"),
		)["build"]["frontendDist"],
		serde_json::Value::Null,
		"base config keeps frontendDist null (Maintain's TauriConfigOverride \
		 supplies the per-host value)"
	);
}

#[test]
fn Grove_Smoke_R6_R18() {
	let R6 = From_Pairs(&[("LandRoute", "Grove")]).expect("grove route");

	assert_eq!(Validate(&R6), Ok(()));

	assert_eq!(R6.Shell, Shell::Enum::Tauri);

	assert_eq!(R6.Workbench, Workbench::Enum::Static);

	assert_eq!(R6.ExtensionHost, ExtensionHost::Enum::GroveWASM);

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

	assert_eq!(R18.ExtensionHost, ExtensionHost::Enum::GroveWASM);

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

/// Finds a file under Rest's compiled tree (`Rest/Target/Microsoft/VSCode`).
fn Rest_File(Relative:&str) -> Option<std::path::PathBuf> {
	let mut Roots:Vec<std::path::PathBuf> = Vec::new();

	if let Ok(Cwd) = std::env::current_dir() {
		Roots.push(Cwd.join("../Rest/Target/Microsoft/VSCode"));

		Roots.push(Cwd.join("Element/Rest/Target/Microsoft/VSCode"));
	}

	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Roots.push(
				Dir.join("../../../../Element/Rest/Target/Microsoft/VSCode"),
			);
		}
	}

	Roots.into_iter().map(|Root| Root.join(Relative)).find(|Path| Path.exists())
}

#[test]
fn Worker_Smoke_R10() {
	let R10 = From_Pairs(&[("LandRoute", "Worker")]).expect("worker route");

	assert_eq!(Validate(&R10), Ok(()));

	assert_eq!(R10.Shell, Shell::Enum::Tauri);

	assert_eq!(R10.Workbench, Workbench::Enum::Static);

	assert_eq!(R10.ExtensionHost, ExtensionHost::Enum::WebWorker);

	assert_eq!(R10.Transport, Transport::Enum::TauriIPC);

	assert_eq!(
		R10.Compile,
		vec!["Static".to_string(), "ExtensionHostWorker".to_string()]
	);

	assert!(
		!Route::Spawns_Cocoon(&R10),
		"R10 has no Node sidecar; the WebWorker extension host runs in \
		 extensionHostWorker.js"
	);

	assert!(Route::Uses_Shims(&R10));

	assert!(Route::Uses_Localhost(&R10));

	assert!(Route::Opens_Window(&R10));

	assert!(Route::Uses_Channel_Server(&R10));

	assert_eq!(
		Route::Initial_URL(&R10, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);

	// The WebWorker extension-host entry the route loads must exist in the
	// Rest tree.
	assert!(
		Rest_File("out/vs/workbench/api/worker/extensionHostWorker.js")
			.is_some(),
		"Rest compiled tree is missing \
		 out/vs/workbench/api/worker/extensionHostWorker.js (R10 WebWorker host)"
	);
}

#[test]
fn Remote_Smoke_R12_R20() {
	let Remote = From_Pairs(&[("LandRoute", "Remote")]).expect("remote route");

	assert_eq!(Validate(&Remote), Ok(()));

	assert_eq!(Remote.Shell, Shell::Enum::Tauri);

	assert_eq!(Remote.Workbench, Workbench::Enum::RemoteWeb);

	assert_eq!(Remote.ExtensionHost, ExtensionHost::Enum::ServerNode);

	assert_eq!(Remote.Transport, Transport::Enum::ServerWS);

	assert_eq!(Remote.Compile, vec!["Static".to_string()]);

	assert!(
		!Route::Spawns_Cocoon(&Remote),
		"R12/R20 uses the remote server extension host, not local Cocoon"
	);

	assert!(!Route::Server_Branch(&Remote));

	assert!(!Route::Uses_Shims(&Remote));

	assert!(!Route::Uses_Localhost(&Remote));

	assert!(Route::Opens_Window(&Remote));

	assert!(!Route::Uses_Channel_Server(&Remote));

	// Remote workbench URL wiring: LandRemoteURL wins, then the server URL,
	// then the localhost fallback.
	assert_eq!(
		Initial_URL_With(
			&Remote,
			"http://localhost:4000",
			"",
			"https://remote.example/",
			""
		),
		"https://remote.example/"
	);

	assert_eq!(
		Initial_URL_With(
			&Remote,
			"http://localhost:4000",
			"",
			"https://remote.example/",
			"folder=%2Fw"
		),
		"https://remote.example/?folder=%2Fw"
	);

	assert_eq!(
		Initial_URL_With(
			&Remote,
			"http://localhost:4000",
			"http://127.0.0.1:9000/",
			"",
			""
		),
		"http://127.0.0.1:9000/"
	);

	assert_eq!(
		Initial_URL_With(&Remote, "http://localhost:4000", "", "", ""),
		"http://localhost:4000/index.html"
	);

	// The remote server entry (`serve.js`) must exist in the Rest tree.
	assert!(
		Rest_File("serve.js").is_some(),
		"Rest tree is missing serve.js (R12/R20 remote server)"
	);
}

#[test]
fn WorkerBrowser_Smoke_R23_R40() {
	let R23 = From_Pairs(&[("LandRoute", "WorkerBrowser")])
		.expect("worker browser route");

	assert_eq!(Validate(&R23), Ok(()));

	assert_eq!(R23.Shell, Shell::Enum::Browser);

	assert_eq!(R23.Workbench, Workbench::Enum::Bundled);

	assert_eq!(R23.ExtensionHost, ExtensionHost::Enum::WebWorker);

	assert_eq!(R23.Transport, Transport::Enum::WebSocketDirect);

	assert_eq!(
		R23.Compile,
		vec!["Static".to_string(), "ExtensionHostWorker".to_string()]
	);

	assert!(
		!Route::Spawns_Cocoon(&R23),
		"R23/R40 has no Node sidecar (offline/PWA browser workbench)"
	);

	assert!(!Route::Uses_Localhost(&R23));

	assert!(
		!Route::Opens_Window(&R23),
		"Browser shell never builds a Tauri window"
	);

	assert!(!Route::Uses_Channel_Server(&R23));

	assert_eq!(
		Route::Initial_URL(&R23, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);
}

#[test]
fn HeadlessWorker_Smoke_R34() {
	let R34 = From_Pairs(&[("LandRoute", "HeadlessWorker")])
		.expect("headless worker route");

	assert_eq!(Validate(&R34), Ok(()));

	assert_eq!(R34.Shell, Shell::Enum::Node);

	assert_eq!(R34.Workbench, Workbench::Enum::None);

	assert_eq!(R34.ExtensionHost, ExtensionHost::Enum::WebWorker);

	assert_eq!(R34.Transport, Transport::Enum::WebSocketDirect);

	assert_eq!(
		R34.Compile,
		vec!["Static".to_string(), "ExtensionHostWorker".to_string()]
	);

	assert!(
		!Route::Spawns_Cocoon(&R34),
		"R34 runs the WebWorker extension host, not Cocoon"
	);

	assert!(!Route::Uses_Shims(&R34));

	assert!(!Route::Uses_Localhost(&R34));

	assert!(!Route::Opens_Window(&R34));

	assert!(!Route::Uses_Channel_Server(&R34));

	assert!(!Route::Server_Branch(&R34));

	assert!(!Route::Embedded_Branch(&R34));
}

#[test]
fn Electron_Smoke_R7() {
	let R7 = From_Pairs(&[("LandRoute", "Electron")]).expect("electron route");

	assert_eq!(Validate(&R7), Ok(()));

	assert_eq!(R7.Shell, Shell::Enum::Electron);

	assert_eq!(R7.Workbench, Workbench::Enum::Desktop);

	assert_eq!(R7.ExtensionHost, ExtensionHost::Enum::ServerNode);

	assert_eq!(R7.Transport, Transport::Enum::ElectronIPC);

	assert_eq!(R7.Compile, vec!["Desktop".to_string()]);

	assert!(!Route::Spawns_Cocoon(&R7));

	assert!(!Route::Uses_Shims(&R7));

	assert!(!Route::Uses_Localhost(&R7));

	assert!(
		!Route::Opens_Window(&R7),
		"legacy Electron shell is not a Tauri window"
	);

	assert!(!Route::Uses_Channel_Server(&R7));

	assert!(!Route::Server_Branch(&R7));

	assert!(!Route::Embedded_Branch(&R7));
}
