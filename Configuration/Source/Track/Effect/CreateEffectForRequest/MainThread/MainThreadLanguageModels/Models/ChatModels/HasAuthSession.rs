//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::HasAuthSession: internal auth-session check

/// Returns whether Mountain stores an authentication session for the internal
/// language-model auth provider (`__<provider-extension>/...`).
pub(crate) fn Fn(
	run_time: &Arc<ApplicationRunTime>,

	ProviderExtension: &str,
) -> bool {
	let Prefix = format!("__{}/", ProviderExtension);

	run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.AuthenticationSessions
		.Keys()
		.into_iter()
		.any(|Key| Key.starts_with(&Prefix))
}

use std::sync::Arc;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
