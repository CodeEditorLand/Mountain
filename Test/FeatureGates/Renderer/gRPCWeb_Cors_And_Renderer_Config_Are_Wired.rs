//! # LibraryMountain::Test::FeatureGates::Renderer::gRPCWeb_Cors_And_Renderer_Config_Are_Wired: gRPCWeb_Cors_And_Renderer_Config_Are_Wired

#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Read = |Relative:&str| {
		fs::read_to_string(Root.join(Relative))
			.unwrap_or_else(|Error| panic!("{Relative}: {Error}"))
	};

	let Initialize = Read("Configuration/Source/Vine/Server/Initialize.rs");

	assert!(
		Initialize.contains("accept_http1(true)")
			&& Initialize.contains("gRPCWebLayer"),

		"Vine Initialize must accept HTTP/1.1 and mount gRPCWebLayer"
	);

	let gRPCWeb = Read_Tree("Configuration/Source/Vine/Server/gRPCWeb");

	for Marker in [
		"application/grpc-web",

		"ACCESS_CONTROL_ALLOW_ORIGIN",

		"ACCESS_CONTROL_ALLOW_HEADERS",

		"grpc-status",

		"TrailerFlag",

		"gRPCWebLayer",

		"gRPCWebBody",
	] {
		assert!(gRPCWeb.contains(Marker), "gRPCWeb.rs missing {Marker}");
	}

	let WindowBuild = Read(
		"Configuration/Source/Binary/Build/Builder/WindowBuild/WindowBuild.rs",
	);

	for Marker in [
		"__LAND_GRPC_ENDPOINT__",

		"__LAND_GRPC_TOKEN__",

		"__LAND_GRPC_SHELL__",

		"Vine::Security::Token::SessionToken::Fn()",
	] {
		assert!(
			WindowBuild.contains(Marker),

			"WindowBuild.rs missing {Marker}"
		);
	}

	let Bridge =
		Read("../Sky/Source/Function/Sky/Bridge/Function/CreategRPCBridge.ts");

	assert!(
		Bridge.contains("__LAND_GRPC_ENDPOINT__")
			&& Bridge.contains("__LAND_GRPC_TOKEN__")
			&& Bridge.contains(
				"CreategRPCChannelClient(ResolvegRPCClientOptions())"
			),

		"Sky LoadgRPCRendererClient must pass injected endpoint/token/shell"
	);

	let gRPC_Client = Read(
		"../Wind/Source/Service/gRPCChannelClient/Transport/CreateNativeH2Transport.ts",
	);

	assert!(
		gRPC_Client.contains("IsLoopbackgRPCEndpoint")
			&& gRPC_Client
				.contains("CaPath required for a non-loopback https endpoint"),

		"NativeH2 TLS must restrict trust-all to loopback and require CaPath otherwise"
	);
}

use std::{fs, path::{Path, PathBuf}};

use LibraryMountain::Generated_Transport;

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
