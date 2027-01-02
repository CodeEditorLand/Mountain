//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::LifecycleRegistry: the single process-local lifecycle registry

/// The single process-local lifecycle registry.
pub(crate) static Const: LazyLock<Mutex<Registry>> =
	LazyLock::new(|| Mutex::new(Registry::default()));

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::super::super::Types::Registry::TypesRegistryRow as Registry;
