//! # LibraryMountain::Test::Grove: Grove service registry command tests
//!
//! ## Contract
//!
//! - `Grove_Register_Answers_Service_Registration_Result`:
//!   `grove:registerService` with Grove's `ServiceRegistration` payload answers
//!   `{success, service_id, error, timestamp}` (`success: true`, fresh
//!   `service_id`, `error: null`, `timestamp > 0`); numeric `service_type` and
//!   JSON-string payloads are accepted.
//! - `Grove_Rejects_Malformed_Registration`: a missing/invalid payload or
//!   unknown `service_type` answers `success: false` with an `error` string
//!   (never a silent null).
//! - `Grove_Service_Lifecycle`: register → `getServiceInfo` returns the stored
//!   registration → `updateService` replaces it → `heartbeat` succeeds →
//!   `getAllServices` contains it → `unregisterService` removes it →
//!   `getServiceInfo` falls back to the placeholder → `heartbeat` on the
//!   removed id answers `success: false` with `Unknown service`.
//! - `Grove_Route_Table`: all six `grove:*` commands route to `Some`, an
//!   unknown `grove:*` command returns `None`.
//! - `Grove_Spine_Effect_Domain`: the gRPC/Spine effect domain
//!   (`Track::Effect::CreateEffectForRequest::Grove`) matches every `grove:*`
//!   method, builds an effect for `grove:registerService`, and returns `None`
//!   for non-`grove:*` methods.
//!
//! ## Limits
//!
//! - Exercises the pure `Grove::Route` command surface; the Spine transport
//!   that delivers `grove:*` frames is Grove's side.
//! - Uses a unique service name per test; the registry is process-wide.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use LibraryMountain::IPC::WindServiceHandlers::Grove::Route;
use serde_json::{Value, json};

/// Runs one `grove:*` command and unwraps its JSON reply.
fn Call(Command:&str, Arguments:&[Value]) -> Value {
	Route(Command, Arguments)
		.unwrap_or_else(|| panic!("{Command} must route"))
		.unwrap_or_else(|Error| panic!("{Command} must answer JSON: {Error}"))
}

#[test]
fn Grove_Register_Answers_Service_Registration_Result() {
	let Registration = json!({
		"capabilities": ["wasm-runtime", "native-rust", "cocoon-compatible"],
		"endpoint": "127.0.0.1:50050",
		"metadata": { "auto_reconnect": true, "features": ["wasm", "native", "ipc"], "host_type": "grove" },
		"name": "grove-wasm-register-test",
		"service_type": "ExtensionHost",
		"version": "0.0.1",
	});

	let Reply = Call("grove:registerService", &[Registration.clone()]);

	assert_eq!(Reply["success"], json!(true), "{Reply}");

	assert_eq!(Reply["error"], json!(null), "{Reply}");

	let Service_ID =
		Reply["service_id"].as_str().expect("service_id must be a string");

	assert!(Service_ID.starts_with("grove-"), "{Service_ID}");

	assert!(Reply["timestamp"].as_u64().is_some_and(|T| T > 0));

	// Numeric service_type (0 = ExtensionHost) is accepted too.
	let Numeric = json!({
		"capabilities": [],
		"endpoint": "127.0.0.1:50050",
		"metadata": null,
		"name": "grove-wasm-numeric-test",
		"service_type": 0,
		"version": "0.0.1",
	});

	let Numeric_Reply = Call("grove:registerService", &[Numeric]);

	assert_eq!(Numeric_Reply["success"], json!(true), "{Numeric_Reply}");

	// A JSON string carrying the registration payload is accepted too.
	let Encoded = json!(
		json!({
			"capabilities": [],
			"endpoint": "127.0.0.1:50050",
			"metadata": null,
			"name": "grove-wasm-string-test",
			"service_type": "ExtensionHost",
			"version": "0.0.1",
		})
		.to_string()
	);

	let String_Reply = Call("grove:registerService", &[Encoded]);

	assert_eq!(String_Reply["success"], json!(true), "{String_Reply}");

	let _ =
		Call("grove:unregisterService", &[json!({ "serviceId": Service_ID })]);
}

#[test]
fn Grove_Rejects_Malformed_Registration() {
	let Missing = Call("grove:registerService", &[]);

	assert_eq!(Missing["success"], json!(false));

	assert!(Missing["error"].as_str().is_some_and(|E| !E.is_empty()));

	let No_Name =
		Call("grove:registerService", &[json!({ "version": "1.0.0" })]);

	assert_eq!(No_Name["success"], json!(false));

	assert!(
		No_Name["error"]
			.as_str()
			.is_some_and(|E| E.contains("registration.name"))
	);

	let Bad_Type = Call(
		"grove:registerService",
		&[json!({
			"name": "grove-bad-type",
			"service_type": "NotAServiceType",
		})],
	);

	assert_eq!(Bad_Type["success"], json!(false));

	assert!(
		Bad_Type["error"]
			.as_str()
			.is_some_and(|E| E.contains("unknown service_type"))
	);
}

#[test]
fn Grove_Service_Lifecycle() {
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

#[test]
fn Grove_Route_Table() {

	for Command in [
		"grove:registerService",

		"grove:updateService",

		"grove:heartbeat",

		"grove:unregisterService",

		"grove:getServiceInfo",

		"grove:getAllServices",
	] {
		assert!(
			Route(Command, &[]).is_some(),

			"{Command} must route to a handler"
		);
	}

	assert!(Route("grove:unknownCommand", &[]).is_none());

	assert!(Route("storage:get", &[]).is_none());
}

#[test]
fn Grove_Spine_Effect_Domain() {

	use LibraryMountain::Track::Effect::CreateEffectForRequest::Grove as Grove_Effect;

	assert!(Grove_Effect::Matches("grove:registerService"));

	assert!(Grove_Effect::Matches("grove:getAllServices"));

	assert!(!Grove_Effect::Matches("storage:get"));

	assert!(
		Grove_Effect::CreateEffect::<tauri::Wry>(
			"grove:registerService",

			json!({ "name": "grove-spine-effect-test" }),
		)
		.is_some_and(|Effect| Effect.is_ok()),

		"grove:registerService must build a Spine effect"
	);

	assert!(
		Grove_Effect::CreateEffect::<tauri::Wry>("storage:get", json!({}))
			.is_none(),

		"non-grove method must not match the Grove effect domain"
	);
}
