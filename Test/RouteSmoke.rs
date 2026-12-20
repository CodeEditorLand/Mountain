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
//! - `MUST` fail (never skip) when the Rest tree (`serve.js`) is missing.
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
