//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Uri::MirrorExternalURIOpener: legacy opener mirror

use std::sync::Arc;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

/// Mirrors one opener registration into the legacy scheme-keyed
/// `Feature.ExternalURIOpeners` index. `UriOpeners` stays the multi-opener
/// source of truth; the mirror keeps older readers working (last registration
/// per scheme wins there).
pub(crate) fn Fn(
	RunTime:&Arc<ApplicationRunTime>,

	Schemes:&[String],

	ExtensionID:&str,

	OpenerID:&str,
) {
	use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::Struct as ExternalURIOpenerRegistration;

	let Openers =
		&RunTime.Environment.ApplicationState.Feature.ExternalURIOpeners;

	for Scheme in Schemes {
		let _ = Openers.insert(
			Scheme.to_string(),
			ExternalURIOpenerRegistration {
				Scheme:Scheme.to_string(),

				ExtensionID:ExtensionID.to_string(),

				OpenerID:OpenerID.to_string(),
			},
		);
	}
}
