//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::RequestIDValidationMatchesTheHeaderFormat: request id validation matches the header format

#[test]
fn Request_ID_Validation_Matches_The_Header_Format() {
	assert_eq!(
		ValidRequestID::Fn("1234ABCD:1:2:3:4"),
		Some(String::from("1234ABCD:1:2:3:4"))
	);

	assert!(ValidRequestID::Fn("1234:1:2").is_none());

	assert!(ValidRequestID::Fn("zz:1:2:3:4").is_none());
}

use super::super::Path::ValidRequestID;
