//! # LibraryMountain::Vine::Server::RendererService::Tests::ParameterValidationRejectsOverFourMegabytes: parameter validation rejects payloads above the four-megabyte ceiling

#[test]
fn Parameter_Validation_Rejects_Over_Four_Megabytes() {
	assert!(
		ValidateParameter::Fn(&vec![
			0u8;
			ServiceConfig::MaxParameterBytes::Const
		])
		.is_ok()
	);

	assert!(
		ValidateParameter::Fn(&vec![
			0u8;
			ServiceConfig::MaxParameterBytes::Const + 1
		])
		.is_err()
	);
}

use super::super::{Contract::ServiceConfig, Protocol::ValidateParameter};
