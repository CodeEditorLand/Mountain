//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::ManualRedirectTargetIsValidated: manual redirect targets require https without credentials and resolve relative locations

#[test]
fn Manual_Redirect_Target_Is_Validated() {
	let Request = "https://api.github.com/repos/o/r/zipball";

	assert_eq!(
		ManualRedirectTarget::Fn(
			Some("https://codeload.github.com/o/r/zip/refs/heads/main"),
			Request
		),
		Ok(String::from(
			"https://codeload.github.com/o/r/zip/refs/heads/main"
		))
	);

	assert_eq!(
		ManualRedirectTarget::Fn(Some("/repositories/1/zipball"), Request),
		Ok(String::from("https://api.github.com/repositories/1/zipball"))
	);

	assert_eq!(
		ManualRedirectTarget::Fn(None, Request)
			.expect_err("missing location")
			.1,
		"malformedResponse"
	);

	assert_eq!(
		ManualRedirectTarget::Fn(Some("http://codeload.github.com/x"), Request)
			.expect_err("plain http")
			.1,
		"authorization"
	);

	assert_eq!(
		ManualRedirectTarget::Fn(
			Some("https://user:pass@codeload.github.com/x"),
			Request
		)
		.expect_err("credentials")
		.1,
		"authorization"
	);

	assert_eq!(
		ManualRedirectTarget::Fn(
			Some("https://codeload.github.com/x y"),
			Request
		)
		.expect_err("invalid target")
		.1,
		"malformedResponse"
	);
}

use super::super::Path::ManualRedirectTarget;
