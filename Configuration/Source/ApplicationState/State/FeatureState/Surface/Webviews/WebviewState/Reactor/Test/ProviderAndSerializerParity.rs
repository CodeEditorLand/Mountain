//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Test::ProviderAndSerializerParity: ProviderAndSerializerParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = WebviewState::default();

		let Handle = &State.Webviews;

		assert_eq!(State.ViewProviderCount(), 0);

		assert_eq!(State.SerializerCount(), 0);

		assert!(State.GetViewProvider("view.alpha").is_none());

		assert!(State.GetSerializer("type.alpha").is_none());

		// Register, read, overwrite and unregister a view provider.
		State
			.RegisterViewProvider(
				"view.alpha".to_string(),

				Registration(
					7,

					Some(serde_json::json!({ "retainContext": true })),
				),
			)
			.await;

		assert_eq!(State.ViewProviderCount(), 1);

		let Stored = State.GetViewProvider("view.alpha").expect("provider");

		assert_eq!(Stored.Handle, 7);

		assert_eq!(Stored.Sidecar, "cocoon-main");

		assert_eq!(
			Stored.Options,

			Some(serde_json::json!({ "retainContext": true }))
		);

		assert_eq!(
			Handle
				.Snapshot()
				.ViewProviders
				.get("view.alpha")
				.map(|Registration| Registration.Handle),

			Some(7)
		);

		State
			.RegisterViewProvider(
				"view.alpha".to_string(),

				Registration(9, None),
			)
			.await;

		assert_eq!(State.ViewProviderCount(), 1);

		assert_eq!(
			State.GetViewProvider("view.alpha").map(|Provider| Provider.Handle),

			Some(9)
		);

		assert_eq!(
			State
				.UnregisterViewProvider("view.alpha")
				.await
				.expect("removed provider")
				.Handle,

			9
		);

		assert_eq!(State.ViewProviderCount(), 0);

		assert!(State.GetViewProvider("view.alpha").is_none());

		assert!(State.UnregisterViewProvider("view.alpha").await.is_none());

		// Register, read, overwrite and unregister a panel serializer.
		State
			.RegisterSerializer(
				"type.alpha".to_string(),

				Registration(11, None),
			)
			.await;

		assert_eq!(State.SerializerCount(), 1);

		assert_eq!(
			State
				.GetSerializer("type.alpha")
				.map(|Serializer| Serializer.Handle),

			Some(11)
		);

		State
			.RegisterSerializer(
				"type.alpha".to_string(),

				Registration(13, Some(serde_json::json!({ "priority": 1 }))),
			)
			.await;

		assert_eq!(State.SerializerCount(), 1);

		assert_eq!(
			State
				.GetSerializer("type.alpha")
				.map(|Serializer| Serializer.Handle),

			Some(13)
		);

		assert_eq!(
			State
				.UnregisterSerializer("type.alpha")
				.await
				.expect("removed serializer")
				.Handle,

			13
		);

		assert_eq!(State.SerializerCount(), 0);

		assert!(State.GetSerializer("type.alpha").is_none());

		assert!(State.UnregisterSerializer("type.alpha").await.is_none());

		// The two registration tables are independent even for the same key.
		State
			.RegisterViewProvider("shared".to_string(), Registration(1, None))
			.await;

		State
			.RegisterSerializer("shared".to_string(), Registration(2, None))
			.await;

		assert_eq!(State.ViewProviderCount(), 1);

		assert_eq!(State.SerializerCount(), 1);

		assert_eq!(
			State
				.UnregisterViewProvider("shared")
				.await
				.expect("removed provider")
				.Handle,

			1
		);

		assert_eq!(State.ViewProviderCount(), 0);

		assert_eq!(State.SerializerCount(), 1);

		assert_eq!(
			State.GetSerializer("shared").map(|Serializer| Serializer.Handle),

			Some(2)
		);

		// Clearing active panels does not touch either registration table.
		State.Clear().await;

		assert_eq!(State.SerializerCount(), 1);

		assert_eq!(
			State.GetSerializer("shared").map(|Serializer| Serializer.Handle),

			Some(2)
		);
	});
}

fn Registration(
	Handle:u32,

	Options:Option<serde_json::Value>,
) -> WebviewProviderRegistration {

	WebviewProviderRegistration {
		Handle,

		Sidecar:"cocoon-main".to_string(),

		Options,
	}
}

use crate::ApplicationState::State::FeatureState::Surface::Webviews::{
	WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
	WebviewState::WebviewsWebviewState as WebviewState,
};
