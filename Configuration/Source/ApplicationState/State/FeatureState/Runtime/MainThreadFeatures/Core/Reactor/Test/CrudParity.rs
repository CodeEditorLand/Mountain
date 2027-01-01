//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::CrudParity: CrudParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// Run the exact same operation sequence against the reactor handle and
		// the unchanged mutex registry, asserting every result matches.
		let Reactor = Registry::default();

		let Legacy = LegacyRegistry::default();

		assert_eq!(Reactor.IsEmpty(), Legacy.IsEmpty());

		assert_eq!(Reactor.Len(), Legacy.Len());

		assert_eq!(Reactor.Get("missing"), Legacy.Get("missing"));

		assert_eq!(Reactor.Contains("missing"), Legacy.Contains("missing"));

		assert_eq!(Reactor.Keys(), Legacy.Keys());

		assert_eq!(Reactor.Values(), Legacy.Values());

		assert_eq!(
			Reactor.Insert("b", json!({ "n":1 })).await,

			Legacy.Insert("b", json!({ "n":1 }))
		);

		assert_eq!(
			Reactor.Insert("a", json!({ "n":2 })).await,

			Legacy.Insert("a", json!({ "n":2 }))
		);

		assert_eq!(
			Reactor.Insert("b", json!({ "n":3 })).await,

			Legacy.Insert("b", json!({ "n":3 }))
		);

		assert_eq!(Reactor.Keys(), Legacy.Keys());

		assert_eq!(Reactor.Values(), Legacy.Values());

		assert_eq!(
			Reactor
				.Update("a", |Value_| {
					Value_["n"] = json!(5);
				})
				.await,

			Legacy.Update("a", |Value_| {
				Value_["n"] = json!(5);
			})
		);

		assert_eq!(
			Reactor.Update("missing", |_| {}).await,

			Legacy.Update("missing", |_| {})
		);

		assert_eq!(
			Reactor
				.UpdateEntry("a", |Object| {
					Object.insert("flag".to_string(), json!(true));
				})
				.await,

			Legacy.UpdateEntry("a", |Object| {
				Object.insert("flag".to_string(), json!(true));
			})
		);

		assert_eq!(
			Reactor.UpdateEntry("missing", |_| {}).await,

			Legacy.UpdateEntry("missing", |_| {})
		);

		Reactor.Insert("scalar", json!(7)).await;

		Legacy.Insert("scalar", json!(7));

		assert_eq!(
			Reactor
				.UpdateEntry("scalar", |Object| {
					Object.insert("x".to_string(), json!(1));
				})
				.await,

			Legacy.UpdateEntry("scalar", |Object| {
				Object.insert("x".to_string(), json!(1));
			})
		);

		assert_eq!(Reactor.Get("scalar"), Legacy.Get("scalar"));

		assert_eq!(
			Reactor.Merge("a", json!({ "extra":4 })).await,

			Legacy.Merge("a", json!({ "extra":4 }))
		);

		assert_eq!(
			Reactor.Merge("fresh", json!({ "k":1 })).await,

			Legacy.Merge("fresh", json!({ "k":1 }))
		);

		assert_eq!(
			Reactor.Merge("scalar", json!({ "replaced":true })).await,

			Legacy.Merge("scalar", json!({ "replaced":true }))
		);

		Reactor.Append("list", json!(1)).await;

		Legacy.Append("list", json!(1));

		Reactor.Append("list", json!(2)).await;

		Legacy.Append("list", json!(2));

		Reactor.Append("scalar2", json!("x")).await;

		Legacy.Append("scalar2", json!("x"));

		Reactor.AppendField("object", "items", json!("a")).await;

		Legacy.AppendField("object", "items", json!("a"));

		Reactor.AppendField("object", "items", json!("b")).await;

		Legacy.AppendField("object", "items", json!("b"));

		Reactor.AppendField("object", "items", json!("c")).await;

		Legacy.AppendField("object", "items", json!("c"));

		assert_eq!(
			Reactor.SetField("object", "name", json!("named")).await,

			Legacy.SetField("object", "name", json!("named"))
		);

		assert_eq!(
			Reactor.SetField("missing", "name", json!("none")).await,

			Legacy.SetField("missing", "name", json!("none"))
		);

		assert_eq!(Reactor.Increment("count").await, Legacy.Increment("count"));

		assert_eq!(Reactor.Increment("count").await, Legacy.Increment("count"));

		assert_eq!(Reactor.Keys(), Legacy.Keys());

		assert_eq!(Reactor.Values(), Legacy.Values());

		assert_eq!(Reactor.Len(), Legacy.Len());

		assert_eq!(Reactor.IsEmpty(), Legacy.IsEmpty());

		assert_eq!(Reactor.Remove("a").await, Legacy.Remove("a"));

		assert_eq!(Reactor.Remove("a").await, Legacy.Remove("a"));

		assert_eq!(Reactor.Keys(), Legacy.Keys());

		Reactor.Clear().await;

		Legacy.Clear();

		assert_eq!(Reactor.Keys(), Legacy.Keys());

		assert_eq!(Reactor.Values(), Legacy.Values());

		assert_eq!(Reactor.IsEmpty(), Legacy.IsEmpty());

		assert_eq!(Reactor.Get("b"), None);

		assert_eq!(Reactor.Contains("b"), false);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::{
	Legacy as LegacyRegistry,
	CoreRegistryRowType as Registry,
};

use serde_json::json;
