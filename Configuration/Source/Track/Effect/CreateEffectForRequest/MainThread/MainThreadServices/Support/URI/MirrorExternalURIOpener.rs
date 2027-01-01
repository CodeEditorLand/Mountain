//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::URI::MirrorExternalURIOpener: legacy opener mirror

/// Mirrors one opener registration into the legacy scheme-keyed
/// `Feature.ExternalURIOpeners` index. `URIOpeners` stays the multi-opener
/// source of truth; the mirror keeps older readers working (last registration
/// per scheme wins there).
///
/// Async because the mirror is actor-owned under `ReactorMainThread`; the
/// additive `InsertExternalURIOpener` helper has the same signature in both
/// storage modes.
pub(crate) async fn Fn(
	RunTime: &Arc<ApplicationRunTime>,

	Schemes: &[String],

	ExtensionID: &str,

	OpenerID: &str,
) {
	use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration;

	for Scheme in Schemes {
		RunTime
			.Environment
			.ApplicationState
			.Feature
			.InsertExternalURIOpener(
				Scheme.to_string(),
				ExternalURIOpenerRegistration {
					Scheme: Scheme.to_string(),

					ExtensionID: ExtensionID.to_string(),

					OpenerID: OpenerID.to_string(),
				},
			)
			.await;
	}
}

use std::sync::Arc;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
