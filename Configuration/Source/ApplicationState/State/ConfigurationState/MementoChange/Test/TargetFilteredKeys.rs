//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Test::TargetFilteredKeys: TargetFilteredKeys

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ConfigurationState::default();

		let TargetEvents:Arc<Mutex<Vec<Scope>>> =
			Arc::new(Mutex::new(Vec::new()));

		let _TargetSubscription = {
			let Sink = Arc::clone(&TargetEvents);

			State.OnDidChangeMementoTarget(None, move |Scope| {
				Sink.lock().expect("target events lock").push(Scope);
			})
		};

		// Empty scopes have no keys for either target.
		for CurrentScope in [Scope::Global, Scope::WorkSpace] {
			assert!(State.GetMementoKeys(CurrentScope).is_empty());

			assert!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::Machine)
					.is_empty()
			);

			assert!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::User)
					.is_empty()
			);
		}

		for CurrentScope in [Scope::Global, Scope::WorkSpace] {
			let ScopeEvents:Arc<Mutex<Vec<Event>>> =
				Arc::new(Mutex::new(Vec::new()));

			let _ScopeSubscription = {
				let Sink = Arc::clone(&ScopeEvents);

				State.OnDidChangeMementoValue(
					CurrentScope,

					None,

					move |Event| {
						Sink.lock()
							.expect("value events lock")
							.push(Event.clone());
					},
				)
			};

			// First targeted store: value event with target, target event.
			TargetEvents.lock().expect("target events lock").clear();

			ScopeEvents.lock().expect("value events lock").clear();

			State
				.SetMementoValue(
					CurrentScope,

					"test.target1".to_string(),

					json!("value1"),

					Some(Target::Machine),

					false,
				)
				.await;

			assert_eq!(
				State.GetMementoKeysForTarget(CurrentScope, Target::Machine),

				vec!["test.target1".to_string()]
			);

			assert!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::User)
					.is_empty()
			);

			assert!(
				State
					.GetMementoKeys(CurrentScope)
					.contains(&"test.target1".to_string())
			);

			assert_eq!(
				*TargetEvents.lock().expect("target events lock"),
				vec![CurrentScope]
			);

			{
				let Events = ScopeEvents.lock().expect("value events lock");

				let Event = Events
					.iter()
					.find(|Event| Event.Body.Key.as_deref() == Some("test.target1"))
					.expect("value event");

				assert_eq!(Event.Body.Scope, CurrentScope);

				assert_eq!(Event.Body.Target, Some(Target::Machine));

				assert_eq!(Event.Body.External, false);

				assert_eq!(Event.Body.OldValue, None);

				assert_eq!(Event.Body.NewValue, Some(json!("value1")));

				assert_eq!(Event.Body.Kind, Kind::Set);
			}

			// Changed value with the same target: value event, no target event.
			TargetEvents.lock().expect("target events lock").clear();

			ScopeEvents.lock().expect("value events lock").clear();

			State
				.SetMementoValue(
					CurrentScope,

					"test.target1".to_string(),

					json!("otherValue1"),

					Some(Target::Machine),

					false,
				)
				.await;

			assert_eq!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::Machine)
					.len(),

				1
			);

			assert!(
				TargetEvents.lock().expect("target events lock").is_empty()
			);

			{
				let Events = ScopeEvents.lock().expect("value events lock");

				let Event = Events
					.iter()
					.find(|Event| Event.Body.Key.as_deref() == Some("test.target1"))
					.expect("value event");

				assert_eq!(Event.Body.Target, Some(Target::Machine));

				assert_eq!(Event.Body.OldValue, Some(json!("value1")));

				assert_eq!(Event.Body.NewValue, Some(json!("otherValue1")));
			}

			// Same value with a different target: target event, no value event.
			TargetEvents.lock().expect("target events lock").clear();

			ScopeEvents.lock().expect("value events lock").clear();

			State
				.SetMementoValue(
					CurrentScope,

					"test.target1".to_string(),

					json!("otherValue1"),

					Some(Target::User),

					false,
				)
				.await;

			assert_eq!(
				*TargetEvents.lock().expect("target events lock"),
				vec![CurrentScope]
			);

			assert!(ScopeEvents.lock().expect("value events lock").is_empty());

			assert!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::Machine)
					.is_empty()
			);

			assert_eq!(
				State.GetMementoKeysForTarget(CurrentScope, Target::User),

				vec!["test.target1".to_string()]
			);

			// Same value with the same target: neither event.
			TargetEvents.lock().expect("target events lock").clear();

			ScopeEvents.lock().expect("value events lock").clear();

			State
				.SetMementoValue(
					CurrentScope,

					"test.target1".to_string(),

					json!("otherValue1"),

					Some(Target::User),

					false,
				)
				.await;

			assert!(
				TargetEvents.lock().expect("target events lock").is_empty()
			);

			assert!(ScopeEvents.lock().expect("value events lock").is_empty());

			// Target change MACHINE -> USER -> MACHINE emits each time; a
			// repeat of MACHINE emits nothing.
			State
				.SetMementoValue(
					CurrentScope,

					"test.target5".to_string(),

					json!("value1"),

					Some(Target::Machine),

					false,
				)
				.await;

			assert_eq!(
				*TargetEvents.lock().expect("target events lock"),
				vec![CurrentScope]
			);

			TargetEvents.lock().expect("target events lock").clear();

			State
				.SetMementoValue(
					CurrentScope,

					"test.target5".to_string(),

					json!("value1"),

					Some(Target::User),

					false,
				)
				.await;

			assert_eq!(
				*TargetEvents.lock().expect("target events lock"),
				vec![CurrentScope]
			);

			TargetEvents.lock().expect("target events lock").clear();

			State
				.SetMementoValue(
					CurrentScope,

					"test.target5".to_string(),

					json!("value1"),

					Some(Target::Machine),

					false,
				)
				.await;

			assert_eq!(
				*TargetEvents.lock().expect("target events lock"),
				vec![CurrentScope]
			);

			TargetEvents.lock().expect("target events lock").clear();

			State
				.SetMementoValue(
					CurrentScope,

					"test.target5".to_string(),

					json!("value1"),

					Some(Target::Machine),

					false,
				)
				.await;

			assert!(
				TargetEvents.lock().expect("target events lock").is_empty()
			);

			State.ClearMementoValue(CurrentScope, "test.target5", false).await;

			TargetEvents.lock().expect("target events lock").clear();

			ScopeEvents.lock().expect("value events lock").clear();

			// Build up three MACHINE keys.
			State
				.SetMementoValue(
					CurrentScope,

					"test.target1".to_string(),

					json!("value1"),

					Some(Target::Machine),

					false,
				)
				.await;

			State
				.SetMementoValue(
					CurrentScope,

					"test.target2".to_string(),

					json!("value2"),

					Some(Target::Machine),

					false,
				)
				.await;

			State
				.SetMementoValue(
					CurrentScope,

					"test.target3".to_string(),

					json!("value3"),

					Some(Target::Machine),

					false,
				)
				.await;

			assert_eq!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::Machine)
					.len(),

				3
			);

			// Remove target4: target event plus value event, count restored.
			State
				.SetMementoValue(
					CurrentScope,

					"test.target4".to_string(),

					json!("value1"),

					Some(Target::Machine),

					false,
				)
				.await;

			assert_eq!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::Machine)
					.len(),

				4
			);

			TargetEvents.lock().expect("target events lock").clear();

			ScopeEvents.lock().expect("value events lock").clear();

			State.ClearMementoValue(CurrentScope, "test.target4", false).await;

			assert_eq!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::Machine)
					.len(),

				3
			);

			assert_eq!(
				*TargetEvents.lock().expect("target events lock"),
				vec![CurrentScope]
			);

			{
				let Events = ScopeEvents.lock().expect("value events lock");

				let Event = Events
					.iter()
					.find(|Event| Event.Body.Key.as_deref() == Some("test.target4"))
					.expect("removal event");

				assert_eq!(Event.Body.Kind, Kind::Clear);

				assert_eq!(Event.Body.Target, None);

				assert_eq!(Event.Body.OldValue, Some(json!("value1")));

				assert_eq!(Event.Body.NewValue, None);
			}

			// Whole-map replacement without target markers clears metadata.
			TargetEvents.lock().expect("target events lock").clear();

			State
				.ReplaceMementoValues(
					CurrentScope,

					BBTreeMap::from([("fresh".to_string(), json!(1))]),

					false,
				)
				.await;

			assert!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::Machine)
					.is_empty()
			);

			assert!(
				State
					.GetMementoKeysForTarget(CurrentScope, Target::User)
					.is_empty()
			);

			assert_eq!(
				State.GetMementoKeys(CurrentScope),

				vec!["fresh".to_string()]
			);

			assert_eq!(
				*TargetEvents.lock().expect("target events lock"),
				vec![CurrentScope]
			);
		}

		// Unfiltered keys include records whose target metadata has not
		// propagated; filtered keys exclude them
		// (storageService.test.ts:57-64).
		State.ReplaceMementoValues(Scope::Global, BBTreeMap::new(), false).await;

		let MarkerEvents:Arc<Mutex<Vec<Event>>> =
			Arc::new(Mutex::new(Vec::new()));

		let _MarkerSubscription = {
			let Sink = Arc::clone(&MarkerEvents);

			State.OnDidChangeMementoValue(Scope::Global, None, move |Event| {
				Sink.lock().expect("value events lock").push(Event.clone());
			})
		};

		TargetEvents.lock().expect("target events lock").clear();

		MarkerEvents.lock().expect("value events lock").clear();

		State
			.SetMementoValue(
				Scope::Global,

				"test.independentRecord".to_string(),

				json!("content"),

				Some(Target::Machine),

				false,
			)
			.await;

		assert_eq!(
			State.GetGlobalMementoKeysForTarget(Target::Machine),

			vec!["test.independentRecord".to_string()]
		);

		TargetEvents.lock().expect("target events lock").clear();

		MarkerEvents.lock().expect("value events lock").clear();

		// Raw TARGET_KEY write with an empty marker map resets metadata.
		State
			.SetMementoValue(
				Scope::Global,

				TARGET_KEY.to_string(),

				json!("{}"),

				Some(Target::Machine),

				false,
			)
			.await;

		assert_eq!(
			*TargetEvents.lock().expect("target events lock"),
			vec![Scope::Global]
		);

		assert!(MarkerEvents.lock().expect("value events lock").is_empty());

		assert!(
			State
				.GetGlobalMementoKeys()
				.contains(&"test.independentRecord".to_string())
		);

		assert!(State.GetGlobalMementoKeys().contains(&TARGET_KEY.to_string()));

		assert!(
			State.GetGlobalMementoKeysForTarget(Target::Machine).is_empty()
		);

		assert!(
			State
				.GetMementoKeysForTarget(Scope::Global, Target::Machine)
				.is_empty()
		);

		// Scope-specific wrappers agree with the generic key views.
		State
			.SetMementoValue(
				Scope::WorkSpace,

				"workspace.key".to_string(),

				json!(1),

				Some(Target::User),

				false,
			)
			.await;

		assert_eq!(
			State.GetWorkSpaceMementoKeysForTarget(Target::User),

			vec!["workspace.key".to_string()]
		);

		assert_eq!(
			State.GetWorkSpaceMementoKeys(),

			State.GetMementoKeys(Scope::WorkSpace)
		);

		assert_eq!(
			State.GetGlobalMementoKeysForTarget(Target::User),

			State.GetMementoKeysForTarget(Scope::Global, Target::User)
		);

		// Explicit targeted helpers and ClearGlobalMementoValue update
		// metadata.
		State
			.SetGlobalMementoValueWithTarget(
				"helper.machine".to_string(),

				json!("m"),

				Target::Machine,
			)
			.await;

		State
			.SetWorkSpaceMementoValueWithTarget(
				"helper.user".to_string(),

				json!("u"),

				Target::User,
			)
			.await;

		assert!(
			State
				.GetGlobalMementoKeysForTarget(Target::Machine)
				.contains(&"helper.machine".to_string())
		);

		assert!(
			State
				.GetWorkSpaceMementoKeysForTarget(Target::User)
				.contains(&"helper.user".to_string())
		);

		State.ClearGlobalMementoValue("helper.machine").await;

		assert!(
			!State
				.GetGlobalMementoKeysForTarget(Target::Machine)
				.contains(&"helper.machine".to_string())
		);

		assert_eq!(State.GetGlobalMementoValue("helper.machine"), None);
	});
}

use std::sync::{Arc, Mutex};

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Event::MementoChangeEventRow as Event,
		Kind::MementoChangeKindEnum as Kind,
		Scope::MementoChangeScopeEnum as Scope,
		Target::Enum as Target,
		TargetKey::Const as TARGET_KEY,
	},
	StateConfigurationState as ConfigurationState,
};

use bbtree::unsync::BBTreeMap;
