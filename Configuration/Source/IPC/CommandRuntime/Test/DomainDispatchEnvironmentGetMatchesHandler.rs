//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchEnvironmentGetMatchesHandler: environment:get parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;
		use Store::Foundation::Vocabulary::IPC as Wire;

		use super::super::Dispatch;

		// Any existing process variable must come back as its exact JSON
		// string value.
		if let Some((Key, Expected)) = std::env::vars().next() {
			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(
					Wire::IPC::Environment::Get::Const,
					&[json!(Key)]
				)
				.await,
				Some(Ok(json!(Expected)))
			);
		}

		// Missing key matches the existing handler's error string.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::Domain>(Wire::IPC::Environment::Get::Const, &[])
				.await,
			Some(Err("Missing environment key".to_string()))
		);

		// Non-string keys are refused by the typed decoder before dispatch.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::IPC::Environment::Get::Const,
				&[json!(17)]
			)
			.await,
			Some(Err("Argument environment key must be a string".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::IPC::Environment::Get::Const,
				&[json!(null)]
			)
			.await,
			Some(Err("Argument environment key must be a string".to_string()))
		);

		// An unset variable matches the handler's provider error text.
		let Unset = format!(
			"LAND_REACTOR_DOMAIN_COMMANDS_UNSET_{}_VARIABLE",
			std::process::id()
		);

		assert!(std::env::var(&Unset).is_err());

		let ExpectedError = format!(
			"Failed to get environment variable: {}",
			std::env::var(&Unset).unwrap_err()
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::IPC::Environment::Get::Const,
				&[json!(Unset)]
			)
			.await,
			Some(Err(ExpectedError))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;