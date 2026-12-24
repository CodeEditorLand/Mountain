//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity::IsScheme: fn

/// Whether `Value` is a valid RFC 3986 URI scheme name: an ASCII letter
/// followed by letters, digits, `+`, `-` or `.`.
pub(crate) fn Fn(Value:&str) -> bool {
	let mut Chars = Value.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() => {},

		_ => return false,
	}

	Chars.all(|Each| {
		Each.is_ascii_alphanumeric() || matches!(Each, '+' | '-' | '.')
	})
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};
use Common::{
	Environment::Values::DTO::LogLevel::Enum as LogLevel,
	Environment::Values::DTO::UiKind::Enum as UiKind,
	Error::Common as Error_Common,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Manager;
use url::Url;
use super::super::super::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;
