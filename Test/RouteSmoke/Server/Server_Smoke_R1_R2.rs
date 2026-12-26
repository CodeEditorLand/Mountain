//! # LibraryMountain::Test::RouteSmoke::Server::Server_Smoke_R1_R2: Server_Smoke_R1_R2

#[test]
fn Fn() {

	for Name in ["Server", "ServerBrowser", "ServerNode"] {
		let Route = Route::Lookup::Preset::Fn(Name)
			.unwrap_or_else(|| panic!("preset {Name}"));

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Name} must validate"
		);

		assert_eq!(Route.Workbench, Workbench::Enum::Enum::Server, "{Name}");

		assert!(Route::Branch::Predicate::Server_Branch::Fn(&Route), "{Name}");

		assert_eq!(Route.Compile, vec!["Server".to_string()], "{Name}");

		assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Route), "{Name}");
	}

	assert!(
		!Route::Branch::Predicate::Opens_Window::Fn(
			&Route::Lookup::Preset::Fn("ServerNode").expect("ServerNode")
		),

		"pure Node shell must not open a Tauri window"
	);

	let Script =
		ServerManagement::Discovery::ResolveServeScriptStandalone::Fn()
			.expect("serve.js must exist for the R1/R2 smoke gate");

	let Port = portpicker::pick_unused_port().expect("free loopback port");

	let Data_Dir = std::env::temp_dir()
		.join(format!("land-route-smoke-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Data_Dir);

	std::fs::create_dir_all(&Data_Dir).expect("create server data dir");

	let Args = ServerManagement::Endpoint::Args::Fn(Port, &Data_Dir);

	let URL = ServerManagement::Endpoint::URL::Fn(Port);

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
		.block_on(ServerManagement::Health::WaitHealthy::Fn(
			&URL,

			Duration::from_secs(60),
		))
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
		Dimension::{ExtensionHost, Shell, Transport, Workbench},
		Lookup::Preset,
		Resolution::{self, From_Pairs, Validate},
		URL::{self, Initial_URL, Initial_URL_With},
	},
};

use crate::Support::{
	ChildGuard::Struct::Struct as Child_Guard,
	Cocoon_Bootstrap_Paths::Fn as Cocoon_Bootstrap_Paths,
	Rest_File::Fn as Rest_File,
};
