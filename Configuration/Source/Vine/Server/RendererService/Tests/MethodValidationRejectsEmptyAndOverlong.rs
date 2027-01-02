//! # LibraryMountain::Vine::Server::RendererService::Tests::MethodValidationRejectsEmptyAndOverlong: method validation rejects empty and overlong method names

#[test]
fn Method_Validation_Rejects_Empty_And_Overlong() {
	assert!(ValidateMethod::Fn("file:stat").is_ok());

	assert!(ValidateMethod::Fn("").is_err());

	assert!(
		ValidateMethod::Fn(
			&"x".repeat(ServiceConfig::MaxMethodNameLength::Const)
		)
		.is_ok()
	);

	assert!(
		ValidateMethod::Fn(
			&"x".repeat(ServiceConfig::MaxMethodNameLength::Const + 1)
		)
		.is_err()
	);
}

use super::super::{Contract::ServiceConfig, Protocol::ValidateMethod};
