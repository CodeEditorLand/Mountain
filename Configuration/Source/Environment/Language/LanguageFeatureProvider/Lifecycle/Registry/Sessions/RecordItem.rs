//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::RecordItem: records one or more `ItemProvided` sessions from a provide reply and returns the number of sessions recorded

/// Records one or more `ItemProvided` sessions from a provide reply and returns
/// the number of sessions recorded.
pub(crate) fn Fn(Handle: u32, Kind: Kind, Reply: &Value) -> u32 {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	if !Registry.Providers.contains_key(&Handle) {
		dev_log!(
			"language",
			"warn: [Lifecycle] recording item for unregistered provider handle {}",
			Handle
		);

		Registry.Providers.insert(
			Handle,
			Provider {
				Kind,
				Phase: Phase::ProviderRegistered,
				SessionCount: 0,
			},
		);
	}

	let mut Recorded = 0u32;

	match Reply {
		Value::Array(Items) => {
			for Item in Items {
				let Some(SessionID) = Item
					.get("_cacheId")
					.and_then(SessionIDOf)
					.or_else(|| Item.get("cacheId").and_then(SessionIDOf))
					.or_else(|| {
						match Kind {
							Kind::CallHierarchy | Kind::TypeHierarchy => {
								Item.get("_sessionId").and_then(SessionIDOf)
							},

							_ => None,
						}
					})
				else {
					continue;
				};

				let Session = Registry
					.Sessions
					.entry((Handle, Kind, SessionID))
					.or_insert(Session {
						ItemCount: 0,
						Phase: Phase::ItemProvided,
					});

				Session.Phase = Phase::ItemProvided;

				Session.ItemCount = Session.ItemCount.saturating_add(1);

				Recorded = Recorded.saturating_add(1);
			}
		},

		_ => {
			if let Some(SessionID) = ReplySessionIDOf(Kind, Reply) {
				let Session = Registry
					.Sessions
					.entry((Handle, Kind, SessionID))
					.or_insert(Session {
						ItemCount: 0,
						Phase: Phase::ItemProvided,
					});

				Session.Phase = Phase::ItemProvided;

				Session.ItemCount = Session.ItemCount.saturating_add(1);

				Recorded = 1;
			}
		},
	}

	if Recorded > 0 {
		if let Some(Provider) = Registry.Providers.get_mut(&Handle) {
			Provider.SessionCount =
				Provider.SessionCount.saturating_add(Recorded);
		}
	}

	Recorded
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::super::{
	super::Types::{
		Kind::TypesKindEnum as Kind,
		Phase::TypesPhaseEnum as Phase,
		Provider::TypesProvider as Provider,
		Registry::TypesRegistryRow as Registry,
		Session::TypesSession as Session,
	},
	Lifecycle::{
		LifecycleRegistry::Const as LifecycleRegistry,
		ProviderRegistered::Fn as ProviderRegistered,
		ReplySessionIDOf::Fn as ReplySessionIDOf,
		SessionIDOf::Fn as SessionIDOf,
	},
};
