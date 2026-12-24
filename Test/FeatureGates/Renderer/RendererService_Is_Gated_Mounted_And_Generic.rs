//! # LibraryMountain::Test::FeatureGates::Renderer::RendererService_Is_Gated_Mounted_And_Generic: RendererService_Is_Gated_Mounted_And_Generic

#[test]
fn Fn() {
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

	let Service = Read_Tree("Configuration/Source/Vine/Server/RendererService");

	assert!(
		Service.contains("impl RendererServiceTrait for Struct"),
		"the tonic renderer service trait must be implemented"
	);

	assert!(
		Service.contains("DispatchRendererMethod::Fn("),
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
