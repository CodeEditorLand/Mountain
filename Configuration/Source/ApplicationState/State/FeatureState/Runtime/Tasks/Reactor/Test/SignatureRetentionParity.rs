//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Test::SignatureRetentionParity: SignatureRetentionParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Tasks::default();

		let Last = MaxRetainedSignatures as u64;

		for Index in 0..=Last {
			State.RememberTaskSignature(format!("sig-{Index:04}"), Index).await;
		}

		// 1025 signatures leave one excess: the lexicographically first
		// signature is evicted even though it was inserted first.
		assert_eq!(State.TaskIDForSignature("sig-0000"), None);

		assert_eq!(State.TaskIDForSignature("sig-0001"), Some(1));

		assert_eq!(State.TaskIDForSignature("sig-1024"), Some(1024));

		let Count = State.Reactor.Read(|Snapshot| {
			Snapshot.TaskSignatures.range_cloned::<String, _>(..).count()
		});

		assert_eq!(Count, MaxRetainedSignatures);

		// Replacing an existing signature neither grows the map nor evicts
		// another entry.
		State.RememberTaskSignature("sig-0001".to_string(), 9999).await;

		assert_eq!(State.TaskIDForSignature("sig-0001"), Some(9999));

		assert_eq!(State.TaskIDForSignature("sig-0002"), Some(2));

		assert_eq!(State.TaskIDForSignature("sig-1024"), Some(1024));

		let Count = State.Reactor.Read(|Snapshot| {
			Snapshot.TaskSignatures.range_cloned::<String, _>(..).count()
		});

		assert_eq!(Count, MaxRetainedSignatures);

		// A lexicographically smallest new signature is evicted immediately.
		State.RememberTaskSignature("aaa".to_string(), 7).await;

		assert_eq!(State.TaskIDForSignature("aaa"), None);

		assert_eq!(State.TaskIDForSignature("sig-0001"), Some(9999));

		// A lexicographically largest new signature survives and evicts the
		// first remaining signature ("sig-0001").
		State.RememberTaskSignature("zzz".to_string(), 8).await;

		assert_eq!(State.TaskIDForSignature("sig-0001"), None);

		assert_eq!(State.TaskIDForSignature("zzz"), Some(8));

		assert_eq!(State.TaskIDForSignature("sig-0002"), Some(2));
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::{
	MaxRetainedSignatures::Const as MaxRetainedSignatures,
	Struct as Tasks,
};
