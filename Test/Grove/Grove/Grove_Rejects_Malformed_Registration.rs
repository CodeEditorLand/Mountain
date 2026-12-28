//! # LibraryMountain::Test::Grove::Grove::Grove_Rejects_Malformed_Registration: Grove_Rejects_Malformed_Registration

#[test]
fn Fn() {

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

use crate::Support::Call::Fn as Call;

use LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route;

use serde_json::{Value, json};
