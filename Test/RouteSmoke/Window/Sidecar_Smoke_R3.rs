//! # LibraryMountain::Test::RouteSmoke::Window::Sidecar_Smoke_R3: Sidecar_Smoke_R3

#[test]
fn Fn() {

	for (Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::DimensionWorkbench::Static),

		("Sky", Workbench::Enum::DimensionWorkbench::Sky),

		("Bundled", Workbench::Enum::DimensionWorkbench::Bundled),
	] {
		let Route = Route::Lookup::Preset::Fn(Name)
			.unwrap_or_else(|| panic!("preset {Name}"));

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Name} must validate"
		);

		assert_eq!(Route.Shell, Shell::Enum::DimensionShell::Tauri, "{Name}");

		assert_eq!(Route.Workbench, Workbench_Value, "{Name}");

		assert_eq!(
			Route.ExtensionHost,

			ExtensionHost::Enum::DimensionExtensionHost::CocoonNode,

			"{Name}"
		);

		assert_eq!(Route.Transport, Transport::Enum::DimensionTransportEnum::TauriIPC, "{Name}");

		assert_eq!(
			Route.Compile,

			vec!["Static".to_string(), "ExtensionHost".to_string()],

			"{Name}"
		);

		assert!(
			Route::Branch::Predicate::Spawns_Cocoon::Fn(&Route),

			"{Name} must spawn Cocoon"
		);

		assert!(Route::Branch::Predicate::Uses_Shims::Fn(&Route), "{Name}");

		assert!(Route::Branch::Predicate::Uses_Localhost::Fn(&Route), "{Name}");

		assert!(Route::Branch::Predicate::Opens_Window::Fn(&Route), "{Name}");

		// Sky keeps the legacy TauriMainProcessService bridge; the vanilla
		// TauriIPC workbench routes (Sidecar/Bundled) use the R5 channel
		// server.
		if Workbench_Value == Workbench::Enum::DimensionWorkbench::Sky {
			assert!(
				!Route::Branch::Predicate::Uses_Channel_Server::Fn(&Route),

				"{Name}"
			);
		} else {
			assert!(
				Route::Branch::Predicate::Uses_Channel_Server::Fn(&Route),

				"{Name}"
			);
		}

		assert!(!Route::Branch::Predicate::Server_Branch::Fn(&Route), "{Name}");

		assert!(
			!Route::Branch::Predicate::Embedded_Branch::Fn(&Route),

			"{Name}"
		);

		assert_eq!(
			Route::URL::Initial_URL::Fn(
				&Route,

				"http://localhost:4000",

				"",

				""
			),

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
	ChildGuard::Struct::SupportChildGuard as Child_Guard,
	Cocoon_Bootstrap_Paths::Fn as Cocoon_Bootstrap_Paths,
	Rest_File::Fn as Rest_File,
};
