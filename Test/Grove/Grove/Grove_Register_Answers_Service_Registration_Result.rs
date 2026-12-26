//! # LibraryMountain::Test::Grove::Grove::Grove_Register_Answers_Service_Registration_Result: Grove_Register_Answers_Service_Registration_Result

#[test]
fn Fn() {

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

use crate::Support::Call::Fn as Call;

use LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route;

use serde_json::{Value, json};
