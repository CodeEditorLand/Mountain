//! # LibraryMountain::Environment::Language::EmbeddingProviderRefresh::Schedule: detached refresh scheduling

/// Schedules the embedding model-set refresh after a synchronous
/// `EmbeddingProviders` prune, when a Tokio runtime is current.
///
/// Returns `true` when the refresh task was spawned; outside a Tokio runtime
/// it returns `false` without spawning and never panics.
pub(crate) fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	HandleText:&str,
) -> bool {
	let Ok(RunTime) = tokio::runtime::Handle::try_current() else {
		return false;
	};

	if !super::Should_Schedule::Fn(!HandleText.is_empty(), true) {
		return false;
	}

	let Environment = Environment.clone();

	let HandleText = HandleText.to_string();

	RunTime.spawn(async move {
		#[cfg(feature = "ReactorMainThread")]
		{
			let Models = &Environment
				.ApplicationState
				.Feature
				.MainThread
				.LanguageModels;

			// The synchronous handler enqueued `RemoveDetached`; awaiting an
			// ordered write through the same registry actor guarantees that
			// command was applied before the refresh reads the snapshot.
			let _ = Models.EmbeddingProviders.Remove(&HandleText).await;
		}

		#[cfg(not(feature = "ReactorMainThread"))]
		let _ = &HandleText;

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment::Fn(
			&Environment,
		)
		.await;
	});

	true
}
