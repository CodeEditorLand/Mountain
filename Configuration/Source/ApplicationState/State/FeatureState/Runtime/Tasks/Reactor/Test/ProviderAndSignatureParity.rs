//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Test::ProviderAndSignatureParity: ProviderAndSignatureParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Tasks::default();

		assert!(State.Providers().is_empty());

		assert!(!State.HasProviders());

		State.RegisterProvider(5, "npm").await;

		State.RegisterProvider(2, "shell").await;

		State.RegisterProvider(9, "npm").await;

		assert!(State.HasProviders());

		// Providers are listed in ascending handle order with the stored
		// `{ handle, type }` shape.
		assert_eq!(
			State.Providers(),

			vec![
				json!({ "handle": 2, "type": "shell" }),

				json!({ "handle": 5, "type": "npm" }),

				json!({ "handle": 9, "type": "npm" }),
			]
		);

		// The first matching provider in ascending handle order wins.
		assert_eq!(State.ProviderHandleForType("npm"), Some(5));

		assert_eq!(State.ProviderHandleForType("shell"), Some(2));

		assert_eq!(State.ProviderHandleForType("missing"), None);

		// Registering an existing handle replaces its type.
		State.RegisterProvider(2, "process").await;

		assert_eq!(
			State.Providers(),

			vec![
				json!({ "handle": 2, "type": "process" }),

				json!({ "handle": 5, "type": "npm" }),

				json!({ "handle": 9, "type": "npm" }),
			]
		);

		assert_eq!(State.ProviderHandleForType("shell"), None);

		assert_eq!(State.ProviderHandleForType("process"), Some(2));

		// Unregistering removes only that handle; absent handles are no-ops.
		State.UnregisterProvider(5).await;

		assert_eq!(
			State.Providers(),

			vec![
				json!({ "handle": 2, "type": "process" }),

				json!({ "handle": 9, "type": "npm" }),
			]
		);

		assert_eq!(State.ProviderHandleForType("npm"), Some(9));

		State.UnregisterProvider(404).await;

		assert_eq!(State.Providers().len(), 2);

		State.UnregisterProvider(2).await;

		State.UnregisterProvider(9).await;

		assert!(State.Providers().is_empty());

		assert!(!State.HasProviders());

		// Signatures resolve, overwrite and refuse unknown keys.
		assert_eq!(State.TaskIDForSignature("missing"), None);

		State.RememberTaskSignature("alpha".to_string(), 10).await;

		State.RememberTaskSignature("beta".to_string(), 11).await;

		assert_eq!(State.TaskIDForSignature("alpha"), Some(10));

		assert_eq!(State.TaskIDForSignature("beta"), Some(11));

		assert_eq!(State.TaskIDForSignature("missing"), None);

		State.RememberTaskSignature("alpha".to_string(), 12).await;

		assert_eq!(State.TaskIDForSignature("alpha"), Some(12));

		assert_eq!(State.TaskIDForSignature("beta"), Some(11));
	});
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::RuntimeTasksRow as Tasks;
