//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Test::ReadFacadeParity: ReadFacadeParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ScannedExtensions::default();

		State
			.AddOrUpdate("acme.b".to_string(), Extension("acme.b", "Bee"))
			.await;

		State
			.AddOrUpdate("acme.a".to_string(), Extension("acme.a", "Aye"))
			.await;

		State
			.AddOrUpdate("acme.c".to_string(), Extension("acme.c", "Sea"))
			.await;

		let Handle = &State.ScannedExtensions;

		// `scan` over the full range visits ascending identifiers.
		let mut Scanned = Vec::new();

		assert_eq!(
			Handle.scan::<String, ()>(.., |Identifier, Extension| {
				Scanned.push((Identifier.clone(), Extension.Name.clone()));

				std::ops::ControlFlow::Continue(())
			}),

			None
		);

		assert_eq!(
			Scanned,

			vec![
				("acme.a".to_string(), "Aye".to_string()),

				("acme.b".to_string(), "Bee".to_string()),

				("acme.c".to_string(), "Sea".to_string())
			]
		);

		// `scan` honours range bounds and stops on `Break`.
		let mut Partial = Vec::new();

		assert_eq!(
			Handle.scan::<String, String>(
				"acme.b".to_string()..,

				|Identifier, _| {
					Partial.push(Identifier.clone());

					if Identifier == "acme.c" {
						return std::ops::ControlFlow::Break(
							"acme.c".to_string(),
						);
					}

					std::ops::ControlFlow::Continue(())
				},
			),

			Some("acme.c".to_string())
		);

		assert_eq!(Partial, vec!["acme.b".to_string(), "acme.c".to_string()]);

		// `range_cloned` honours range bounds, keeps ascending order and hands
		// out detached clones.
		let Keys:Vec<String> = Handle
			.range_cloned::<String, _>("acme.b".to_string()..)
			.map(|(Identifier, _)| Identifier)
			.collect();

		assert_eq!(Keys, vec!["acme.b".to_string(), "acme.c".to_string()]);

		let Detached:Vec<(String, ExtensionDescriptionStateDTO)> =
			Handle.range_cloned::<String, _>(..).collect();

		assert_eq!(Detached.len(), 3);

		let mut Mutated = Detached[0].1.clone();

		Mutated.Name = "Mutated".to_string();

		assert_eq!(
			State.Get("acme.a").map(|Extension| Extension.Name),

			Some("Aye".to_string())
		);

		// `read` and `contains_key` behave like `BBTreeMap` for both owned and
		// borrowed key forms.
		assert_eq!(
			Handle.read(&"acme.a".to_string(), |Stored, Extension| {
				(Stored.clone(), Extension.Name.clone())
			}),

			Some(("acme.a".to_string(), "Aye".to_string()))
		);

		assert_eq!(
			Handle.read("acme.b", |_, Extension| Extension.Name.clone()),

			Some("Bee".to_string())
		);

		assert_eq!(
			Handle.read("acme.missing", |_, Extension| Extension.Name.clone()),

			None
		);

		assert!(Handle.contains_key("acme.a"));

		assert!(Handle.contains_key(&"acme.c".to_string()));

		assert!(!Handle.contains_key("acme.missing"));

		assert!(!Handle.is_empty());

		assert_eq!(Handle.len(), 3);

		// `Read` exposes the whole immutable snapshot map directly.
		let Direct =
			Handle.Read(|Map| Map.keys().cloned().collect::<Vec<String>>());

		assert_eq!(
			Direct,

			vec![
				"acme.a".to_string(),

				"acme.b".to_string(),

				"acme.c".to_string()
			]
		);

		assert!(std::sync::Arc::ptr_eq(
			&Handle.Snapshot(),

			&State.ScannedExtensions.Snapshot()
		));

		State.Clear().await;

		assert!(Handle.is_empty());

		assert_eq!(Handle.len(), 0);
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow as ScannedExtensions,
};

fn Extension(Identifier:&str, Name:&str) -> ExtensionDescriptionStateDTO {

	ExtensionDescriptionStateDTO::CreateMinimal(
		json!({ "value": Identifier }),

		Name.to_string(),

		"1.0.0".to_string(),

		"acme".to_string(),
	)
	.expect("minimal extension")
}
