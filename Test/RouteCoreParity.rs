//! # LibraryMountain::Test::RouteCoreParity: runtime route predicates match the former per-preset compile gates
//!
//! ## Contract
//!
//! - Every flavor and both plans now compile the unified `FeatureCore`
//!   (`FeatureCore = [RouteServer, RouteWindow, RouteEmbedded, RouteIPC,
//!   RouteCocoon]`, included in `default`). This opt-in regression test pins
//!   the runtime adapter that keeps each flavor's behavior unchanged:
//!   `Route::Branch::Feature::Required_Features::Fn` and the individual
//!   predicates must select exactly the capabilities the former compile-time
//!   gate policy selected from Shell/Workbench/ExtensionHost/Transport.
//! - `FeatureCore_Is_Default_And_Implies_Route_Capabilities`: the Mountain
//!   manifest declares the core in `default` and implies all five gates.
//! - `Runtime_Predicates_Match_Former_Compile_Gates`: for every one of the 23
//!   named presets, the runtime predicates reproduce the old per-preset gate
//!   selection (so `PostSetup` starts Vine only for Cocoon/Vine routes,
//!   `OutputAppend` coalesces only for those routes, `Dirs::Resolve` creates
//!   only the active flavor's directories, and shutdown stops a server only
//!   when one could have started).
//! - `Vine_Predicate_Excludes_Non_Vine_Flavors`: Electron, Minimal, Static,
//!   Worker, Server, Remote, Headless-ServerNode and Node/Browser server
//!   presets do not start Vine or coalesce output through it.
//!
//! Run with `cargo test -p Mountain --test RouteCoreParity` (opt-in test
//! target; a normal build never compiles or runs it). Pure: never spawns a
//! process, touches the filesystem or mutates the environment.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use LibraryMountain::Route::{
	self,
	Branch::{
		Feature::Required_Features,
		Predicate::{
			Embedded_Branch,
			Opens_Window,
			Server_Branch,
			Spawns_Cocoon,
			Uses_Channel_Server,
			Uses_Vine_Server,
			Uses_gRPC_Renderer,
		},
	},
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::Preset,
	Record::RouteRecordRow as Route_Record,
};
use Common::Domain::Route::Presets;

/// The former compile-time gate policy, expressed independently from raw
/// dimensions so a drift in the runtime predicates fails this test.
fn former_gate_selected(Route: &Route_Record, Gate: &str) -> bool {
	match Gate {
		"RouteServer" => {
			Route.Workbench == Workbench::Enum::DimensionWorkbench::Server
		},

		"RouteWindow" => {
			Route.Shell == Shell::Enum::DimensionShell::Tauri
				&& Route.Workbench != Workbench::Enum::DimensionWorkbench::None
		},

		"RouteEmbedded" => {
			Route.Workbench == Workbench::Enum::DimensionWorkbench::Embedded
		},

		"RouteIPC" => {
			matches!(
				Route.Transport,
				Transport::Enum::DimensionTransportEnum::TauriChannel
					| Transport::Enum::DimensionTransportEnum::TauriIPC
			) && Route.Workbench != Workbench::Enum::DimensionWorkbench::Sky
		},

		"RouteCocoon" => {
			matches!(
				Route.ExtensionHost,
				ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
					| ExtensionHost::Enum::DimensionExtensionHost::CocoonInProcess
			) || matches!(
				Route.Transport,
				Transport::Enum::DimensionTransportEnum::VinegRPC
					| Transport::Enum::DimensionTransportEnum::VinegRPCWeb
			)
		},

		_ => false,
	}
}

fn former_gates(Route: &Route_Record) -> Vec<&'static str> {
	["RouteServer", "RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"]
		.into_iter()
		.filter(|Gate| former_gate_selected(Route, Gate))
		.collect()
}

#[test]
fn FeatureCore_Is_Default_And_Implies_Route_Capabilities() {
	let Manifest_Path =
		std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");

	let Text = std::fs::read_to_string(&Manifest_Path)
		.expect("Mountain manifest readable");

	let Features_Block = Text
		.split_once("[features]")
		.map(|(_, After)| {
			After.split_once("\n[").map(|(Block, _)| Block).unwrap_or(After)
		})
		.expect("Mountain [features] table");

	assert!(
		Feature_List(Features_Block, "default")
			.expect("Mountain default list")
			.iter()
			.any(|Each| Each == "FeatureCore"),
		"default features must include the unified FeatureCore"
	);

	let Core = Feature_List(Features_Block, "FeatureCore")
		.expect("FeatureCore declared");

	for Gate in [
		"RouteServer",
		"RouteWindow",
		"RouteEmbedded",
		"RouteIPC",
		"RouteCocoon",
	] {
		assert!(
			Core.iter().any(|Each| Each == Gate),

			"FeatureCore must imply {Gate}"
		);
	}

	for Gate in [
		"RouteServer",

		"RouteWindow",

		"RouteEmbedded",

		"RouteIPC",

		"RouteCocoon",
	] {
		assert!(
			Feature_List(Features_Block, Gate).is_some(),

			"route capability {Gate} must stay a declared feature"
		);
	}
}

/// Read the quoted string items of one `Name = [ ... ]` feature list from the
/// `[features]` block text. Dependency-free so this test needs no
/// dev-dependency.
fn Feature_List(Block: &str, Name: &str) -> Option<Vec<String>> {

	let mut Lines = Block.lines();

	while let Some(Line) = Lines.next() {
		let Some(Rest) = Line.trim().strip_prefix(Name) else {
			continue;
		};

		let Some(Rest) = Rest.trim_start().strip_prefix('=') else {
			continue;
		};

		let Rest = Rest.trim_start();

		if !Rest.starts_with('[') {
			continue;
		}

		let mut Body = String::from(Rest);

		loop {
			if let Some(End) = Body.find(']') {
				Body.truncate(End);

				break;
			}

			match Lines.next() {
				Some(Next) => {
					Body.push('\n');

					Body.push_str(Next);
				},

				None => return None,
			}
		}

		return Some({
			let Eliminated: Vec<String> = Body
				.split(',')
				.filter_map(|Each| {
					let Trimmed = Each.trim().trim_start_matches('[').trim();

					let Quoted =
						Trimmed.strip_prefix('"')?.strip_suffix('"')?;

					Some(Quoted.to_string())
				})
				.collect();

			Eliminated
		});
	}

	None
}

#[test]
fn Runtime_Predicates_Match_Former_Compile_Gates() {

	for Row in Presets::Const {
		let Route = Preset::Fn(Row.0).expect("preset exists");

		let Actual: Vec<&'static str> = Required_Features::Fn(&Route);

		assert_eq!(
			Actual,

			former_gates(&Route),

			"preset {}: Required_Features must equal the former compile-time gate selection",

			Row.0
		);

		assert_eq!(
			Server_Branch::Fn(&Route),

			former_gate_selected(&Route, "RouteServer"),

			"preset {}: Server_Branch",

			Row.0
		);

		assert_eq!(
			Opens_Window::Fn(&Route),

			former_gate_selected(&Route, "RouteWindow"),

			"preset {}: Opens_Window",

			Row.0
		);

		assert_eq!(
			Embedded_Branch::Fn(&Route),

			former_gate_selected(&Route, "RouteEmbedded"),

			"preset {}: Embedded_Branch",

			Row.0
		);

		assert_eq!(
			Uses_Channel_Server::Fn(&Route),

			former_gate_selected(&Route, "RouteIPC"),

			"preset {}: Uses_Channel_Server",

			Row.0
		);

		assert_eq!(
			Uses_Vine_Server::Fn(&Route),

			former_gate_selected(&Route, "RouteCocoon"),

			"preset {}: Uses_Vine_Server",

			Row.0
		);

		assert_eq!(
			Uses_Vine_Server::Fn(&Route),

			Spawns_Cocoon::Fn(&Route) || Uses_gRPC_Renderer::Fn(&Route),

			"preset {}: Vine server predicate is the Cocoon/Vine gRPC union",

			Row.0
		);
	}
}

#[test]
fn Vine_Predicate_Excludes_Non_Vine_Flavors() {

	// Formerly compiled without RouteCocoon: Vine was never started and output
	// was never coalesced through Vine for these flavors.
	for Name in [
		"Electron",

		"Minimal",

		"Static",

		"Worker",

		"Server",

		"Remote",

		"ServerNode",

		"ServerBrowser",

		"HeadlessWorker",

		"WorkerBrowser",

		"GroveWeb",

		"Grove",
	] {
		let Route = Preset::Fn(Name).expect("preset exists");

		assert!(
			!Uses_Vine_Server::Fn(&Route),

			"{Name} must not start Vine or coalesce output through it"
		);
	}

	// Formerly compiled with RouteCocoon: Vine started and coalescing applied.
	for Name in [
		"Sidecar",

		"Bundled",

		"Embedded",

		"IPC",

		"Sky",

		"VinegRPC",

		"VinegRPCWeb",

		"WorkerVinegRPCWeb",

		"BundledVinegRPCWeb",

		"SkyVinegRPCWeb",

		"Headless",
	] {
		let Route = Preset::Fn(Name).expect("preset exists");

		assert!(
			Uses_Vine_Server::Fn(&Route),

			"{Name} uses the Vine server (Cocoon or Vine transport)"
		);
	}
}
