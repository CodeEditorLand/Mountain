//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::RecordItem: leaf

/// Records one or more `ItemProvided` sessions from a provide reply and returns
/// the number of sessions recorded.
pub(crate) fn Fn(Handle:u32, Kind:Kind, Reply:&Value) -> u32 {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if !Registry.Providers.contains_key(&Handle) {
		dev_log!(
			"language",
			"warn: [Lifecycle] recording item for unregistered provider handle {}",
			Handle
		);

		Registry.Providers.insert(
			Handle,
			Provider { Kind, Phase:Phase::ProviderRegistered, SessionCount:0 },
		);
	}

	let mut Recorded = 0u32;

	match Reply {
		Value::Array(Items) => {
			for Item in Items {
				let Some(SessionId) = Item
					.get("_cacheId")
					.and_then(SessionIdOf)
					.or_else(|| Item.get("cacheId").and_then(SessionIdOf))
					.or_else(|| {
						match Kind {
							Kind::CallHierarchy | Kind::TypeHierarchy => {
								Item.get("_sessionId").and_then(SessionIdOf)
							},

							_ => None,
						}
					})
				else {
					continue;
				};

				let Session = Registry
					.Sessions
					.entry((Handle, Kind, SessionId))
					.or_insert(Session {
						ItemCount:0,
						Phase:Phase::ItemProvided,
					});

				Session.Phase = Phase::ItemProvided;

				Session.ItemCount = Session.ItemCount.saturating_add(1);

				Recorded = Recorded.saturating_add(1);
			}
		},

		_ => {
			if let Some(SessionId) = ReplySessionIdOf(Kind, Reply) {
				let Session = Registry
					.Sessions
					.entry((Handle, Kind, SessionId))
					.or_insert(Session {
						ItemCount:0,
						Phase:Phase::ItemProvided,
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

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::super::super::Types::Phase::Enum as Phase;
use super::super::super::Types::Kind::Enum as Kind;
use super::super::super::Types::Session::Struct as Session;
use super::super::super::Types::Provider::Struct as Provider;
use super::super::super::Types::Registry::Struct as Registry;
use super::super::Lifecycle::LifecycleRegistry::Const as LifecycleRegistry;
use super::super::Lifecycle::SessionIdOf::Fn as SessionIdOf;
use super::super::Lifecycle::ReplySessionIdOf::Fn as ReplySessionIdOf;
use super::super::Lifecycle::ProviderRegistered::Fn as ProviderRegistered;
