//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Test::Profiles_Create_Update_Remove_And_Clean_Up: profile channel test

#[test]
fn Profiles_Create_Update_Remove_And_Clean_Up() {

	Clear();

	let Named = Route("userDataProfiles:createNamedProfile", &[json!("Work")])
		.expect("named arm")
		.expect("named ok");

	let ID = Named["id"].as_str().expect("id").to_string();

	assert_eq!(Named["name"], json!("Work"));

	assert_eq!(
		Route("userDataProfiles:getProfiles", &[])
			.expect("list arm")
			.expect("list ok")
			.as_array()
			.expect("array")
			.len(),

		2
	);

	assert!(
		Route("userDataProfiles:createProfile", &[json!(ID), json!("Dup")])
			.expect("dup arm")
			.is_err()
	);

	assert_eq!(
		Route(
			"userDataProfiles:updateProfile",

			&[json!({ "id": ID }), json!({ "name": "Work 2" })],
		)
		.expect("update arm")
		.expect("update ok")["name"],

		json!("Work 2")
	);

	assert!(
		Route("userDataProfiles:removeProfile", &[json!("default")])
			.expect("remove default arm")
			.is_err()
	);

	assert_eq!(
		Route(
			"userDataProfiles:createTransientProfile",

			&[json!("file:///tmp/ws")],
		)
		.expect("transient arm")
		.expect("transient ok")["transient"],

		json!(true)
	);

	Route("userDataProfiles:cleanUpTransientProfiles", &[])
		.expect("cleanup arm")
		.expect("cleanup ok");

	assert_eq!(
		Route("userDataProfiles:getProfiles", &[])
			.expect("list arm")
			.expect("list ok")
			.as_array()
			.expect("array")
			.len(),

		2,

		"default + Work remain after transient cleanup"
	);

	Route("userDataProfiles:removeProfile", &[json!(ID)])
		.expect("remove arm")
		.expect("remove ok");

	assert_eq!(
		Route("userDataProfiles:getProfiles", &[])
			.expect("list arm")
			.expect("list ok")
			.as_array()
			.expect("array")
			.len(),

		1
	);

	assert!(Route("userDataProfiles:unknown", &[]).is_none());

	Clear();
}

use serde_json::json;

use super::super::{Clear, Route};
