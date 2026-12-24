//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::LifecycleRegistry: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::super::super::Types::Registry::Struct as Registry;
/// The single process-local lifecycle registry.
pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) static Const:LazyLock<Mutex<Registry>> =
	LazyLock::new(|| Mutex::new(Registry::default()));
