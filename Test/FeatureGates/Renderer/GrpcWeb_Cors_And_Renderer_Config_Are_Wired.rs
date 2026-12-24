//! # LibraryMountain::Test::FeatureGates::Renderer::GrpcWeb_Cors_And_Renderer_Config_Are_Wired: GrpcWeb_Cors_And_Renderer_Config_Are_Wired

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};
use LibraryMountain::Generated_Transport;
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Cfg_Features::Fn as Cfg_Features;
use crate::Support::Features::Fn as Features;
use crate::Support::ROUTE_FEATURES::Const as ROUTE_FEATURES;
use crate::Support::Rust_Files::Fn as Rust_Files;
use crate::Support::UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST;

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
			&& Initialize.contains("GrpcWebLayer"),
		"Vine Initialize must accept HTTP/1.1 and mount GrpcWebLayer"
	);

	let GrpcWeb = Read_Tree("Configuration/Source/Vine/Server/GrpcWeb");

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

	let WindowBuild = Read("Configuration/Source/Binary/Build/Builder/WindowBuild/WindowBuild.rs");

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

	let Bridge = Read("../Sky/Source/Function/Sky/Bridge/Function/CreateGrpcBridge.ts");

	assert!(
		Bridge.contains("__LAND_GRPC_ENDPOINT__")
			&& Bridge.contains("__LAND_GRPC_TOKEN__")
			&& Bridge.contains(
				"CreateGrpcChannelClient(ResolveGrpcClientOptions())"
			),
		"Sky LoadGrpcRendererClient must pass injected endpoint/token/shell"
	);

	let Grpc_Client = Read("../Wind/Source/Service/GrpcChannelClient/Transport/CreateNativeH2Transport.ts");

	assert!(
		Grpc_Client.contains("IsLoopbackGrpcEndpoint")
			&& Grpc_Client
				.contains("CaPath required for a non-loopback https endpoint"),
		"NativeH2 TLS must restrict trust-all to loopback and require CaPath otherwise"
	);
}
