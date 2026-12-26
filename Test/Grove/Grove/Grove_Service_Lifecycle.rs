//! # LibraryMountain::Test::Grove::Grove::Grove_Service_Lifecycle: Grove_Service_Lifecycle

#[test]
fn Fn() {

	let Registration = json!({
		"capabilities": ["wasm-runtime"],
		"endpoint": "127.0.0.1:50050",
		"metadata": { "host_type": "grove" },
		"name": "grove-wasm-lifecycle-test",
		"service_type": "ExtensionHost",
		"version": "0.0.1",
	});

	let Registered = Call("grove:registerService", &[Registration.clone()]);

	let Service_ID =
		Registered["service_id"].as_str().expect("service_id").to_string();

	assert_eq!(Registered["success"], json!(true));

	// getServiceInfo returns the stored registration.
	let Info =
		Call("grove:getServiceInfo", &[json!({ "serviceId": Service_ID })]);

	assert_eq!(Info["name"], json!("grove-wasm-lifecycle-test"));

	assert_eq!(Info["service_type"], json!("ExtensionHost"));

	assert_eq!(Info["version"], json!("0.0.1"));

	assert_eq!(Info["capabilities"], json!(["wasm-runtime"]));

	// updateService replaces the registration.
	let Updated = Call(
		"grove:updateService",

		&[json!({
			"registration": {
				"capabilities": ["wasm-runtime", "native-rust"],
				"endpoint": "127.0.0.1:50051",
				"metadata": { "host_type": "grove", "updated": true },
				"name": "grove-wasm-lifecycle-test",
				"service_type": "ExtensionHost",
				"version": "0.2.0",
			},
			"serviceId": Service_ID,
		})],
	);

	assert_eq!(Updated["success"], json!(true), "{Updated}");

	let Info_After =
		Call("grove:getServiceInfo", &[json!({ "serviceId": Service_ID })]);

	assert_eq!(Info_After["version"], json!("0.2.0"));

	assert_eq!(
		Info_After["capabilities"],

		json!(["wasm-runtime", "native-rust"])
	);

	// heartbeat succeeds for a registered service.
	let Beat = Call(
		"grove:heartbeat",

		&[json!({ "serviceId": Service_ID, "timestamp": 1 })],
	);

	assert_eq!(Beat["success"], json!(true), "{Beat}");

	// getAllServices contains the registration.
	let All = Call("grove:getAllServices", &[json!({})]);

	assert!(
		All.as_array()
			.expect("getAllServices must answer an array")
			.iter()
			.any(|Entry| Entry["name"] == json!("grove-wasm-lifecycle-test")),

		"{All}"
	);

	// unregisterService removes it.
	let Removed =
		Call("grove:unregisterService", &[json!({ "serviceId": Service_ID })]);

	assert_eq!(Removed["success"], json!(true), "{Removed}");

	// getServiceInfo falls back to the Grove placeholder.
	let Placeholder =
		Call("grove:getServiceInfo", &[json!({ "serviceId": Service_ID })]);

	assert_eq!(Placeholder["name"], json!(Service_ID));

	assert_eq!(Placeholder["version"], json!("unknown"));

	assert_eq!(Placeholder["service_type"], json!("ExtensionHost"));

	// heartbeat on the removed id refuses with Unknown service.
	let After = Call("grove:heartbeat", &[json!({ "serviceId": Service_ID })]);

	assert_eq!(After["success"], json!(false));

	assert!(
		After["error"].as_str().is_some_and(|E| E.contains("Unknown service"))
	);

	// updateService on an unknown id refuses.
	let Unknown_Update = Call(
		"grove:updateService",

		&[
			json!({ "registration": Registration, "serviceId": "grove-missing" }),
		],
	);

	assert_eq!(Unknown_Update["success"], json!(false));

	assert!(
		Unknown_Update["error"]
			.as_str()
			.is_some_and(|E| E.contains("Unknown service"))
	);
}

use crate::Support::Call::Fn as Call;

use LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route;

use serde_json::{Value, json};
