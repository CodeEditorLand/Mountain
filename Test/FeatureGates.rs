//! # LibraryMountain::Test::FeatureGates: Cargo feature honesty gate
//!
//! ## Contract
//!
//! - `Declared_Features()`: every feature declared in `Cargo.toml`'s
//!   `[features]` table (excluding `default`).
//! - `Cfg_Features()`: every feature name referenced by `cfg(feature = "...")`
//!   (or `cfg(not(feature = "..."))`) under `Configuration/Source/**/*.rs`.
//! - `Every_Cfg_Feature_Is_Declared`: a `cfg(feature)` naming an undeclared
//!   feature fails the gate.
//! - `Route_Features_Gate_Code`: each of `RouteServer`, `RouteWindow`,
//!   `RouteEmbedded`, `RouteIPC`, `RouteCocoon` is declared, is not in
//!   `default` (the build script emits the ones the resolved route needs) and
//!   is referenced by at least one `cfg` site.
//! - `Unwired_Features_Are_Documented`: declared features that gate no code
//!   must be exactly the documented allowlist below (so a new empty feature
//!   fails the gate until it either gates code or is documented here).
//! - `RendererService_Is_Gated_Mounted_And_Generic`: the generic
//!   `RendererService` proto block declares exactly the five generic RPCs, the
//!   Mountain protocol copy is byte-identical to Vine's, the implementation
//!   reuses the shared `dispatch_renderer_method` / `GrpcRendererTransport`
//!   seam with one per-connection `Connections` / `ActiveOperations` table and
//!   no second match table or channel registry, and `Initialize` mounts it
//!   behind the shared interceptor under the `RouteCocoon` gate.
//! - `GrpcWeb_Cors_And_Renderer_Config_Are_Wired`: `Initialize` accepts HTTP/1.1
//!   and mounts `GrpcWebLayer`; the adapter carries gRPC-Web/CORS/trailer
//!   markers; `WindowBuild` injects `__LAND_GRPC_ENDPOINT__`/`_TOKEN__`/`_SHELL__`;
//!   Sky passes them to `CreateGrpcChannelClient`; NativeH2 TLS refuses a
//!   non-loopback `https://` endpoint without `CaPath`.
//! - `Generated_Transport_Manifest_Is_Wired`: `Library.rs` declares
//!   `Generated_Transport` over `Generated/Transport/Manifest.rs` and its
//!   `Entries`/`Channels`/`CLASSIFIED` lengths equal the generated counts.
//!
//! ## Limits
//!
//! - Static text scan: comments and doc strings count as references.
//! - Does not parse `cfg(any(...))`/`cfg(all(...))` specially: the inner
//!   `feature = "..."` tokens are still matched.
//! - The allowlist records existing tier/subsystem flags that `Build.rs` /
//!   profiles select; shrinking it is follow-up work.

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};

/// Declared features that do not yet gate any `cfg(feature = ...)` site.
///
/// Empty: every declared feature now gates code; the honesty gate fails a
/// new empty feature until it either gates code or is documented here.
const UNWIRED_ALLOWLIST:&[&str] = &[];

/// Route-branch features that must gate code and stay in `default`.
const ROUTE_FEATURES:&[&str] =
	&["RouteCocoon", "RouteEmbedded", "RouteIPC", "RouteServer", "RouteWindow"];

/// Reads `Cargo.toml` `[features]` keys plus `default` members.
fn Features() -> (BTreeSet<String>, BTreeSet<String>) {
	let Text = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
	)
	.expect("Cargo.toml");

	let mut Declared = BTreeSet::new();

	let mut Default = BTreeSet::new();

	let mut In_Features = false;

	let mut In_Default = false;

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') {
			In_Features = Trimmed == "[features]";

			In_Default = false;

			continue;
		}

		if !In_Features || Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		if In_Default {
			if let Some(Start) = Trimmed.find('"') {
				if let Some(End) = Trimmed[Start + 1..].find('"') {
					Default.insert(
						Trimmed[Start + 1..Start + 1 + End].to_string(),
					);
				}
			}

			if Trimmed.contains(']') {
				In_Default = false;
			}

			continue;
		}

		if let Some((Name, Rest)) = Trimmed.split_once('=') {
			let Name = Name.trim();

			if Name == "default" {
				In_Default = true;

				for Piece in Rest.split('"').skip(1).step_by(2) {
					Default.insert(Piece.to_string());
				}

				if Rest.contains(']') {
					In_Default = false;
				}
			} else if !Name.is_empty() {
				Declared.insert(Name.to_string());
			}
		}
	}

	(Declared, Default)
}

/// Recursively collects every `.rs` file under `Dir`.
fn Rust_Files(Dir:&Path, Out:&mut Vec<PathBuf>) {
	if let Ok(Entries) = fs::read_dir(Dir) {
		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				Rust_Files(&Path, Out);
			} else if Path.extension().is_some_and(|Ext| Ext == "rs") {
				Out.push(Path);
			}
		}
	}
}

/// Counts `feature = "..."` references per feature across
/// `Configuration/Source`.
fn Cfg_Features() -> BTreeMap<String, usize> {
	let mut Files = Vec::new();

	Rust_Files(
		&Path::new(env!("CARGO_MANIFEST_DIR")).join("Configuration/Source"),
		&mut Files,
	);

	let mut Counts = BTreeMap::new();

	for File in Files {
		let Ok(Text) = fs::read_to_string(&File) else {
			continue;
		};

		let mut Index = 0;

		while let Some(Offset) = Text[Index..].find("feature = \"") {
			let Start = Index + Offset + "feature = \"".len();

			if let Some(End) = Text[Start..].find('"') {
				let Name = &Text[Start..Start + End];

				if !Name.is_empty()
					&& Name.bytes().all(|Byte| Byte.is_ascii_graphic())
				{
					*Counts.entry(Name.to_string()).or_insert(0) += 1;
				}

				Index = Start + End + 1;
			} else {
				break;
			}
		}
	}

	Counts
}

#[test]
fn Every_Cfg_Feature_Is_Declared() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Undeclared:Vec<&String> =
		Counts.keys().filter(|Name| !Declared.contains(*Name)).collect();

	assert!(
		Undeclared.is_empty(),
		"cfg(feature) references undeclared features: {:?}",
		Undeclared
	);
}

#[test]
fn Route_Features_Gate_Code() {
	let (Declared, Default) = Features();

	let Counts = Cfg_Features();

	for Feature in ROUTE_FEATURES {
		assert!(
			Declared.contains(*Feature),
			"route feature {} is not declared",
			Feature
		);

		assert!(
			!Default.contains(*Feature),
			"route feature {} is emitted by the build script, not `default`",
			Feature
		);

		assert!(
			Counts.get(*Feature).copied().unwrap_or(0) > 0,
			"route feature {} gates no cfg site",
			Feature
		);
	}

	let Build = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../Maintain/Configuration/Source/Build/Mountain.rs"),
	)
	.expect("the Maintain Mountain build script source is readable");

	assert!(
		Build.contains("Emit_Route_Features"),
		"the build script must emit the Route* cfg features"
	);

	for Feature in ROUTE_FEATURES {
		assert!(
			Build.contains(&format!("\"{Feature}\"")),
			"the build script must know the route feature {Feature}"
		);
	}
}

#[test]
fn Unwired_Features_Are_Documented() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Unwired:BTreeSet<String> = Declared
		.iter()
		.filter(|Name| !Counts.contains_key(*Name))
		.cloned()
		.collect();

	let Allowed:BTreeSet<String> =
		UNWIRED_ALLOWLIST.iter().map(|Name| Name.to_string()).collect();

	let New_Unwired:Vec<&String> = Unwired.difference(&Allowed).collect();

	let Wired_Now:Vec<&String> = Allowed.difference(&Unwired).collect();

	assert!(
		New_Unwired.is_empty(),
		"declared features that gate no code and are not in \
		 UNWIRED_ALLOWLIST: {:?}",
		New_Unwired
	);

	assert!(
		Wired_Now.is_empty(),
		"UNWIRED_ALLOWLIST entries that now gate code (remove them): {:?}",
		Wired_Now
	);
}

#[test]
fn RendererService_Is_Gated_Mounted_And_Generic() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Proto_Raw = fs::read_to_string(Root.join("../Vine/Proto/Vine.proto"))
		.expect("read Vine proto");

	let Copy_Raw = fs::read_to_string(Root.join("Proto/Vine.proto"))
		.expect("read Mountain protocol copy");

	assert_eq!(
		Proto_Raw, Copy_Raw,
		"protocol authority copy must stay identical"
	);

	let Proto = Proto_Raw.replace("\r\n", "\n");

	let Service_Start = Proto
		.find("service RendererService {")
		.expect("RendererService must be declared");

	let Service_End = Proto[Service_Start..]
		.find("\n}\n")
		.map(|At| Service_Start + At)
		.expect("RendererService block must close");

	let Block = &Proto[Service_Start..Service_End];

	for Rpc in [
		"rpc Call(GenericRequest) returns (GenericResponse);",
		"rpc Notify(GenericNotification) returns (Empty);",
		"rpc Cancel(CancelOperationRequest) returns (Empty);",
		"rpc OpenStream(stream Envelope) returns (stream Envelope);",
		"rpc Watch(GenericNotification) returns (stream Envelope);",
	] {
		assert!(Block.contains(Rpc), "RendererService must declare {Rpc}");
	}

	assert_eq!(Block.matches("rpc ").count(), 5, "only the five generic RPCs");

	assert!(
		!Block.contains("message "),
		"the renderer service must not add a typed message"
	);

	let Service = fs::read_to_string(
		Root.join("Configuration/Source/Vine/Server/RendererService.rs"),
	)
	.expect("read RendererService.rs");

	assert!(
		Service.contains("impl RendererServiceTrait for RendererService"),
		"the tonic renderer service trait must be implemented"
	);

	assert!(
		Service.contains("dispatch_renderer_method("),
		"renderer calls must use the shared dispatch seam"
	);

	assert!(
		Service.contains("GrpcRendererTransport"),
		"the renderer service must use the shared gRPC transport"
	);

	assert!(
		Service.contains("Connections"),
		"the per-connection registry must live in RendererService"
	);

	assert!(
		Service.contains("ActiveOperations"),
		"each connection owns its ActiveOperations table"
	);

	assert!(
		Service.contains("4 * 1024 * 1024"),
		"the renderer surface must cap parameters at 4 MB"
	);

	assert!(
		!Service.contains("Compositional::Lookup!"),
		"the renderer service must not add a second match table"
	);

	assert!(
		!Service.contains("CHANNEL_REGISTRY"),
		"the renderer service must not duplicate the Cocoon channel registry"
	);

	let Initialize = fs::read_to_string(
		Root.join("Configuration/Source/Vine/Server/Initialize.rs"),
	)
	.expect("read Initialize.rs");

	assert!(
		Initialize.contains("RendererServiceServer::new"),
		"RendererService must be mounted on the Vine router"
	);

	assert!(
		Initialize.contains("renderer_service_impl"),
		"Initialize must build the RendererService implementation"
	);

	assert!(
		Initialize.contains("InterceptedService::new"),
		"RendererService must share the session interceptor"
	);

	let VineModule =
		fs::read_to_string(Root.join("Configuration/Source/Vine.rs"))
			.expect("read Mountain Vine.rs")
			.replace("\r\n", "\n");

	assert!(
		VineModule
			.contains("#[cfg(feature = \"RouteCocoon\")]\npub mod Server;"),
		"Vine::Server (and the renderer service) must stay RouteCocoon-gated"
	);
}

#[test]
fn GrpcWeb_Cors_And_Renderer_Config_Are_Wired() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Read = |Relative:&str| {
		fs::read_to_string(Root.join(Relative))
			.unwrap_or_else(|Error| panic!("{Relative}: {Error}"))
	};

	let Initialize = Read("Configuration/Source/Vine/Server/Initialize.rs");

	assert!(
		Initialize.contains("accept_http1(true)") && Initialize.contains("GrpcWebLayer"),
		"Vine Initialize must accept HTTP/1.1 and mount GrpcWebLayer"
	);

	let GrpcWeb = Read("Configuration/Source/Vine/Server/GrpcWeb.rs");

	for Marker in [
		"application/grpc-web",
		"ACCESS_CONTROL_ALLOW_ORIGIN",
		"ACCESS_CONTROL_ALLOW_HEADERS",
		"grpc-status",
		"TrailerFlag",
		"GrpcWebLayer",
		"GrpcWebBody",
	] {
		assert!(GrpcWeb.contains(Marker), "GrpcWeb.rs missing {Marker}");
	}

	let WindowBuild = Read("Configuration/Source/Binary/Build/WindowBuild.rs");

	for Marker in [
		"__LAND_GRPC_ENDPOINT__",
		"__LAND_GRPC_TOKEN__",
		"__LAND_GRPC_SHELL__",
		"Vine::Security::SessionToken()",
	] {
		assert!(WindowBuild.contains(Marker), "WindowBuild.rs missing {Marker}");
	}

	let Bridge = Read("../Sky/Source/Function/Sky/Bridge.ts");

	assert!(
		Bridge.contains("__LAND_GRPC_ENDPOINT__")
			&& Bridge.contains("__LAND_GRPC_TOKEN__")
			&& Bridge.contains("CreateGrpcChannelClient(ResolveGrpcClientOptions())"),
		"Sky LoadGrpcRendererClient must pass injected endpoint/token/shell"
	);

	let Grpc_Client =
		Read("../Wind/Source/Service/GrpcChannelClient.ts");

	assert!(
		Grpc_Client.contains("IsLoopbackGrpcEndpoint")
			&& Grpc_Client.contains("CaPath required for a non-loopback https endpoint"),
		"NativeH2 TLS must restrict trust-all to loopback and require CaPath otherwise"
	);
}

#[test]
fn Generated_Transport_Manifest_Is_Wired() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Library = fs::read_to_string(
		Root.join("Configuration/Source/Library.rs"),
	)
	.expect("read Library.rs");

	assert!(
		Library.contains("Generated_Transport")
			&& Library.contains("Generated/Transport/Manifest.rs"),
		"Library.rs must declare the generated transport manifest module"
	);

	let Entries = LibraryMountain::Generated_Transport::Entries();

	let Channels = LibraryMountain::Generated_Transport::Channels();

	assert_eq!(
		Entries.len(),
		LibraryMountain::Generated_Transport::ENTRY_COUNT,
		"manifest entries count"
	);

	assert_eq!(
		Channels.len(),
		LibraryMountain::Generated_Transport::CHANNEL_COUNT,
		"manifest channels count"
	);

	assert_eq!(
		LibraryMountain::Generated_Transport::CLASSIFIED.len(),
		LibraryMountain::Generated_Transport::CLASSIFIED_COUNT,
		"manifest classified count"
	);
}
