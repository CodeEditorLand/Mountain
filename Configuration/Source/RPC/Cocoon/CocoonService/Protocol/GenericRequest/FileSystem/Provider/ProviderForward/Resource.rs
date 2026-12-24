//! # GenericRequest::FileSystem::Provider::ProviderForward::Resource: URI components builder

use serde_json::Value;

use crate::Environment::FileSystemProvider::Registry;

/// Builds URI components for the first URI argument in `Params`.
pub fn Fn(Params:&Value, Raw:&str) -> Value {
	Registry::Components::ResourceFrom::Fn(Some(Params), Raw)
}
