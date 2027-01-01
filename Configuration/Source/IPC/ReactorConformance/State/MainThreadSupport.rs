//! # LibraryMountain::IPC::ReactorConformance::State::MainThreadSupport: shared MainThread reactor check bodies
//!
//! ## Contract
//!
//! - `Vocabulary(Registry, Label)` runs the complete registry command
//!   vocabulary against one real `Core::Registry::CoreRegistryRowType` handle
//!   and asserts every documented result: fresh reads, insert/replace return
//!   values, `Update`, `UpdateEntry` coercion, shallow `Merge`, `Append`,
//!   `AppendField`, `SetField`, `Increment`, sorted `Keys`, `Values`,
//!   `Snapshot`/`Read`, `Remove` and `Clear`.
//! - `Smoke(Registries, Expected, Family)` asserts that every listed field of a
//!   MainThread family is an independent reactor handle: fresh empty reads,
//!   insert, read-your-writes, cloned handles sharing the latest snapshot
//!   `Arc`, remove and empty again.
//! - `Concurrent(Registry, Label)` drives concurrent inserts, increments,
//!   closure updates and appends through cloned handles and asserts that every
//!   update survives.
//! - `Counter(Counter, Label)` asserts a fresh family counter starts at 1 and
//!   mints contiguous values; `ConcurrentCounter` asserts concurrent `Next`
//!   calls through cloned handles mint every value exactly once.
//!
//! ## Limits
//!
//! - Only compiled under `ReactorMainThread`; feature-off suites report one
//!   `Unsupported` check instead.
//! - The expected values encode the documented reactor semantics; the default
//!   synchronous mutex/atomic implementation is not compared in process.

use std::sync::Arc;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::{
	IDCounter::CoreIDCounterRow as IDCounter,
	Registry::CoreRegistryRowType as Registry,
};

/// Runs the complete registry command vocabulary against one registry handle.
pub async fn Vocabulary(Registry: &Registry, Label: &str) {
	assert!(Registry.IsEmpty(), "{Label}: fresh registry must be empty");

	assert_eq!(Registry.Len(), 0, "{Label}: fresh length");

	assert_eq!(Registry.Get("missing"), None, "{Label}: missing key");

	assert!(!Registry.Contains("missing"), "{Label}: missing contains");

	assert!(Registry.Keys().is_empty(), "{Label}: fresh keys");

	assert!(Registry.Values().is_empty(), "{Label}: fresh values");

	assert_eq!(Registry.Snapshot().len(), 0, "{Label}: fresh snapshot");

	assert_eq!(Registry.Read(|Map| Map.len()), 0, "{Label}: fresh read");

	assert_eq!(
		Registry.Insert("k1", json!({ "n":1 })).await,
		None,
		"{Label}: first insert"
	);

	assert!(Registry.Contains("k1"), "{Label}: contains after insert");

	assert_eq!(Registry.Len(), 1, "{Label}: length after insert");

	assert_eq!(
		Registry.Get("k1"),
		Some(json!({ "n":1 })),
		"{Label}: read after insert"
	);

	assert_eq!(
		Registry.Insert("k1", json!({ "n":2 })).await,
		Some(json!({ "n":1 })),
		"{Label}: replace returns the replaced value"
	);

	assert_eq!(
		Registry.Get("k1"),
		Some(json!({ "n":2 })),
		"{Label}: read after replace"
	);

	assert!(
		Registry
			.Update("k1", |Entry| {
				Entry["n"] = json!(5);
			})
			.await,
		"{Label}: update existing"
	);

	assert!(
		!Registry.Update("missing", |_| {}).await,
		"{Label}: update missing"
	);

	assert_eq!(
		Registry.Get("k1"),
		Some(json!({ "n":5 })),
		"{Label}: update result"
	);

	assert!(
		Registry
			.UpdateEntry("k1", |Entry| {
				Entry.insert("flag".to_string(), json!(true));
			})
			.await,
		"{Label}: update entry existing"
	);

	assert!(
		!Registry.UpdateEntry("missing", |_| {}).await,
		"{Label}: update entry missing"
	);

	assert_eq!(
		Registry.Get("k1"),
		Some(json!({ "n":5, "flag":true })),
		"{Label}: update entry result"
	);

	Registry.Insert("scalar", json!(7)).await;

	assert!(
		Registry
			.UpdateEntry("scalar", |Entry| {
				Entry.insert("x".to_string(), json!(1));
			})
			.await,
		"{Label}: update entry coerces scalar"
	);

	assert_eq!(
		Registry.Get("scalar"),
		Some(json!({ "x":1 })),
		"{Label}: coerced entry"
	);

	assert_eq!(
		Registry.Merge("k1", json!({ "extra":4 })).await,
		Some(json!({ "n":5, "flag":true, "extra":4 })),
		"{Label}: merge existing"
	);

	assert_eq!(
		Registry.Merge("fresh", json!({ "k":1 })).await,
		Some(json!({ "k":1 })),
		"{Label}: merge missing"
	);

	assert_eq!(
		Registry.Get("fresh"),
		Some(json!({ "k":1 })),
		"{Label}: merge read"
	);

	assert_eq!(
		Registry.Merge("scalar", json!({ "replaced":true })).await,
		Some(json!({ "x":1, "replaced":true })),
		"{Label}: merge existing object"
	);

	Registry.Append("list", json!(1)).await;

	Registry.Append("list", json!(2)).await;

	Registry.Append("scalar2", json!("x")).await;

	assert_eq!(
		Registry.Get("list"),
		Some(json!([1, 2])),
		"{Label}: append array"
	);

	assert_eq!(
		Registry.Get("scalar2"),
		Some(json!(["x"])),
		"{Label}: append coerces scalar"
	);

	Registry.AppendField("object", "items", json!("a")).await;

	Registry.AppendField("object", "items", json!("b")).await;

	assert_eq!(
		Registry.Get("object"),
		Some(json!({ "items":["a", "b"] })),
		"{Label}: append field"
	);

	assert!(
		Registry.SetField("object", "name", json!("named")).await,
		"{Label}: set field existing"
	);

	assert!(
		!Registry.SetField("missing", "name", json!("none")).await,
		"{Label}: set field missing"
	);

	assert_eq!(
		Registry.Get("object"),
		Some(json!({ "items":["a", "b"], "name":"named" })),
		"{Label}: set field result"
	);

	assert_eq!(
		Registry.Increment("count").await,
		1,
		"{Label}: first increment"
	);

	assert_eq!(
		Registry.Increment("count").await,
		2,
		"{Label}: second increment"
	);

	assert_eq!(
		Registry.Get("count"),
		Some(json!(2)),
		"{Label}: increment read"
	);

	assert_eq!(
		Registry.Keys(),
		vec![
			"count".to_string(),
			"fresh".to_string(),
			"k1".to_string(),
			"list".to_string(),
			"object".to_string(),
			"scalar".to_string(),
			"scalar2".to_string(),
		],
		"{Label}: keys sorted"
	);

	assert_eq!(Registry.Values().len(), 7, "{Label}: values length");

	assert_eq!(Registry.Snapshot().len(), 7, "{Label}: snapshot length");

	assert_eq!(
		Registry.Read(|Map| Map.len()),
		7,
		"{Label}: borrowed read length"
	);

	assert_eq!(
		Registry.Remove("k1").await,
		Some(json!({ "n":5, "flag":true, "extra":4 })),
		"{Label}: remove existing"
	);

	assert_eq!(Registry.Remove("k1").await, None, "{Label}: remove missing");

	assert_eq!(Registry.Get("k1"), None, "{Label}: read after remove");

	Registry.Clear().await;

	assert!(Registry.IsEmpty(), "{Label}: clear empties");

	assert_eq!(Registry.Len(), 0, "{Label}: length after clear");
}

/// Asserts every listed family registry is an independent reactor handle.
pub async fn Smoke(
	Registries: &[(&str, &Registry)],

	Expected: usize,

	Family: &str,
) {
	assert_eq!(
		Registries.len(),
		Expected,
		"{Family}: every registry field must be listed"
	);

	for (Name, Registry) in Registries {
		assert!(
			Registry.IsEmpty(),
			"{Family}.{Name}: fresh registry must be empty"
		);

		assert_eq!(Registry.Len(), 0, "{Family}.{Name}: fresh length");

		assert_eq!(
			Registry.Insert("probe", json!({ "registry":Name })).await,
			None,
			"{Family}.{Name}: first insert"
		);

		assert_eq!(
			Registry.Get("probe"),
			Some(json!({ "registry":Name })),
			"{Family}.{Name}: read after insert"
		);

		let Clone = (*Registry).clone();

		assert!(
			Arc::ptr_eq(&Clone.Snapshot(), &Registry.Snapshot()),
			"{Family}.{Name}: cloned handles must share the latest snapshot"
		);

		assert_eq!(
			Clone.Remove("probe").await,
			Some(json!({ "registry":Name })),
			"{Family}.{Name}: remove returns the stored value"
		);

		assert!(
			Registry.IsEmpty(),
			"{Family}.{Name}: remove must empty the registry"
		);
	}
}

/// Drives concurrent inserts, increments, updates and appends through clones.
pub async fn Concurrent(Registry: &Registry, Label: &str) {
	let mut Writers = Vec::new();

	for Index in 0..16u32 {
		let Shared = (*Registry).clone();

		Writers.push(
			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					Shared.Insert(format!("key{Index}"), json!(Index)).await;
				},
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime"),
		);
	}

	for Task in Writers {
		Task.await.expect("registry writer task");
	}

	assert_eq!(
		Registry.Len(),
		16,
		"{Label}: every concurrent insert must survive"
	);

	for Index in 0..16u32 {
		assert_eq!(
			Registry.Get(&format!("key{Index}")),
			Some(json!(Index)),
			"{Label}: concurrent insert key{Index} must be readable"
		);
	}

	Registry.Insert("shared", json!(0)).await;

	let mut Increments = Vec::new();

	for _ in 0..32 {
		let Shared = (*Registry).clone();

		Increments.push(
			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move { Shared.Increment("shared").await },
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime"),
		);
	}

	let mut Returned = Vec::new();

	for Task in Increments {
		Returned.push(Task.await.expect("increment task"));
	}

	Returned.sort_unstable();

	assert_eq!(
		Returned,
		(1..=32).collect::<Vec<u64>>(),
		"{Label}: concurrent increments must all land"
	);

	assert_eq!(
		Registry.Get("shared"),
		Some(json!(32)),
		"{Label}: shared counter after increments"
	);

	Registry.Insert("counter", json!({ "n":0 })).await;

	let mut Updates = Vec::new();

	for _ in 0..16 {
		let Shared = (*Registry).clone();

		Updates.push(
			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					Shared
						.UpdateEntry("counter", |Object| {
							let Current = Object
								.get("n")
								.and_then(serde_json::Value::as_u64)
								.unwrap_or(0);

							Object.insert("n".to_string(), json!(Current + 1));
						})
						.await
				},
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime"),
		);
	}

	for Task in Updates {
		assert!(
			Task.await.expect("update task"),
			"{Label}: concurrent update must apply"
		);
	}

	assert_eq!(
		Registry.Get("counter"),
		Some(json!({ "n":16 })),
		"{Label}: concurrent updates must all apply"
	);

	let mut Appends = Vec::new();

	for Index in 0..16u32 {
		let Shared = (*Registry).clone();

		Appends.push(
			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move { Shared.Append("log", json!(Index)).await },
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime"),
		);
	}

	for Task in Appends {
		Task.await.expect("append task");
	}

	assert_eq!(
		Registry.Get("log").expect("log array").as_array().map(Vec::len),
		Some(16),
		"{Label}: every concurrent append must survive"
	);

	assert_eq!(Registry.Len(), 19, "{Label}: final registry length");
}

/// Asserts a fresh family counter starts at 1 and mints contiguous values.
pub async fn Counter(Counter: &IDCounter, Label: &str) {
	assert_eq!(Counter.Peek(), 1, "{Label}: fresh counter must start at 1");

	assert_eq!(Counter.Next().await, 1, "{Label}: first mint");

	assert_eq!(Counter.Next().await, 2, "{Label}: second mint");

	assert_eq!(Counter.Peek(), 3, "{Label}: peek after mints");
}

/// Asserts concurrent `Next` calls through clones mint every value once.
pub async fn ConcurrentCounter(Counter: &IDCounter, Label: &str) {
	let mut Tasks = Vec::new();

	for _ in 0..32 {
		let Shared = (*Counter).clone();

		Tasks.push(
			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move { Shared.Next().await },
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime"),
		);
	}

	let mut Minted = Vec::new();

	for Task in Tasks {
		Minted.push(Task.await.expect("counter mint task"));
	}

	Minted.sort_unstable();

	assert_eq!(
		Minted,
		(1..=32).collect::<Vec<u64>>(),
		"{Label}: concurrent mints must be unique and contiguous"
	);

	assert_eq!(Counter.Peek(), 33, "{Label}: peek after concurrent mints");
}
