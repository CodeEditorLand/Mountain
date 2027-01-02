//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Lookup::ReconcileLifecycle: prunes lifecycle entries whose handle is no longer in the live provider registration map

/// Prunes lifecycle entries whose handle is no longer in the live provider
/// registration map.
///
/// RPC-boundary registrations (gRPC `RegisterProvider`, generic-notification
/// dispatch and the MainThread registration effects) insert directly into
/// `LanguageProviders`; their matching unregistrations remove from that map
/// without calling `Lifecycle::Registry::Lifecycle::ProviderUnregistered::Fn`,
/// so this reconciliation is the self-heal for the lifecycle
/// provider/session/inline-list entries.
pub(crate) fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,
) {
	let mut Live: BBTreeSet<u32> = BBTreeSet::new();

	let _ = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.scan::<u64, ()>(.., |_, Provider| {
			Live.insert(Provider.Handle);

			std::ops::ControlFlow::Continue(())
		});

	Lifecycle::Registry::Lifecycle::Reconcile::Fn(|Handle| {
		Live.contains(&Handle)
	});
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use url::Url;
use bbtree::unsync::BBTreeSet;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};
use super::super::Native::Handle::Fn as Handle;
