//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Test::CrudAndSetAllParity: CrudAndSetAllParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ScannedExtensions::default();

		// Add two entries out of identifier order.
		State
			.AddOrUpdate("acme.b".to_string(), Extension("acme.b", "Bee"))
			.await;

		State
			.AddOrUpdate("acme.a".to_string(), Extension("acme.a", "Aye"))
			.await;

		assert_eq!(State.Count(), 2);

		assert!(State.Contains("acme.a"));

		assert!(State.Contains("acme.b"));

		assert!(!State.Contains("acme.missing"));

		assert!(State.Get("acme.missing").is_none());

		let All = State.GetAll();

		assert_eq!(All.len(), 2);

		assert_eq!(
			All.get("acme.a").map(|Extension| Extension.Name.clone()),

			Some("Aye".to_string())
		);

		assert_eq!(
			All.get("acme.b").map(|Extension| Extension.Name.clone()),

			Some("Bee".to_string())
		);

		// `GetAll` and `Get` hand out detached clones.
		let mut Mutated = State.Get("acme.a").expect("acme.a");

		Mutated.Name = "Mutated".to_string();

		assert_eq!(
			State.Get("acme.a").map(|Extension| Extension.Name),

			Some("Aye".to_string())
		);

		// `range_cloned` yields identifiers in ascending order.
		let Keys:Vec<String> = State
			.ScannedExtensions
			.range_cloned::<String, _>(..)
			.map(|(Identifier, _)| Identifier)
			.collect();

		assert_eq!(Keys, vec!["acme.a".to_string(), "acme.b".to_string()]);

		// Replacement updates the existing identifier without adding a key.
		State
			.AddOrUpdate("acme.a".to_string(), Extension("acme.a", "Updated"))
			.await;

		assert_eq!(State.Count(), 2);

		assert_eq!(
			State.Get("acme.a").map(|Extension| Extension.Name),

			Some("Updated".to_string())
		);

		// Removing an absent identifier is a no-op.
		State.Remove("acme.missing").await;

		assert_eq!(State.Count(), 2);

		State.Remove("acme.b").await;

		assert_eq!(State.Count(), 1);

		assert!(!State.Contains("acme.b"));

		assert!(State.Get("acme.b").is_none());

		// `SetAll` replaces the whole table: old keys disappear, new keys are
		// exactly the supplied map.
		let mut Replacement = BBTreeMap::new();

		Replacement.insert("acme.z".to_string(), Extension("acme.z", "Zee"));

		Replacement.insert("acme.x".to_string(), Extension("acme.x", "Ex"));

		Replacement.insert("acme.y".to_string(), Extension("acme.y", "Why"));

		State.SetAll(Replacement).await;

		assert_eq!(State.Count(), 3);

		assert!(!State.Contains("acme.a"));

		for (Identifier, Name) in
			[("acme.x", "Ex"), ("acme.y", "Why"), ("acme.z", "Zee")]
		{
			assert!(State.Contains(Identifier));

			assert_eq!(
				State.Get(Identifier).map(|Extension| Extension.Name),

				Some(Name.to_string())
			);
		}

		let ReplacedKeys:Vec<String> = State
			.ScannedExtensions
			.range_cloned::<String, _>(..)
			.map(|(Identifier, _)| Identifier)
			.collect();

		assert_eq!(
			ReplacedKeys,

			vec![
				"acme.x".to_string(),

				"acme.y".to_string(),

				"acme.z".to_string()
			]
		);

		// `SetAll` with an empty map clears the table.
		State.SetAll(BBTreeMap::new()).await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		// `Clear` on an already-empty table is a no-op.
		State.Clear().await;

		assert_eq!(State.Count(), 0);

		// `Clear` drops every entry.
		State
			.AddOrUpdate("acme.a".to_string(), Extension("acme.a", "Aye"))
			.await;

		State
			.AddOrUpdate("acme.b".to_string(), Extension("acme.b", "Bee"))
			.await;

		assert_eq!(State.Count(), 2);

		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(!State.Contains("acme.a"));

		assert!(!State.Contains("acme.b"));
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

use bbtree::unsync::BBTreeMap;
