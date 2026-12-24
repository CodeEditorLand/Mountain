//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Test::Route_Answers_Sign_Methods: sign channel routing test
//!

use serde_json::json;

use super::super::Route;

#[test]
fn Route_Answers_Sign_Methods() {
	let Signed = Route("sign:sign", &[json!("payload")])
		.expect("sign arm")
		.expect("sign ok");

	assert!(Signed.is_string());

	assert!(
		Route("sign:createNewMessage", &[json!("payload")])
			.expect("message arm")
			.expect("message ok")
			.as_str()
			.expect("message string")
			.starts_with("payload:")
	);

	assert_eq!(
		Route("sign:validate", &[json!("payload"), Signed.clone()])
			.expect("validate arm")
			.expect("validate ok"),
		json!(true)
	);

	assert_eq!(
		Route(
			"sign:validate",
			&[json!("payload"), json!("not-a-signature")],
		)
		.expect("validate arm")
		.expect("validate ok"),
		json!(false)
	);

	assert!(Route("sign:unknown", &[]).is_none());

	assert!(Route("sign:sign", &[json!(42)]).expect("sign arm").is_err());
}
