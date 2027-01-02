//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::EffectiveConfigurationForRead: returns the effective configuration for a read with `Resource`: global base plus the matching workspaceFolder layer and memory overrides

/// Returns the effective configuration for a read with `Resource`: the merged
/// `GlobalConfiguration` base, overlaid with the workspaceFolder layer that
/// applies to `Resource` (see `LoadFolderLayerForRead`), then with the
/// in-memory `Memory` target layer, which wins over every disk scope. The
/// overlay and precedence are owned by `Runtime::Layers::Layers::Overlay`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource: Option<&Value>,
) -> Result<Value, Error_Common::ErrorCommon> {
	let Global =
		Environment.ApplicationState.Configuration.GetGlobalConfiguration();

	let Folder = LoadFolderLayerForRead(Environment, Resource).await?;

	let Memory =
		Environment.ApplicationState.Configuration.GetMemoryConfiguration();

	Ok(super::super::super::Runtime::Layers::Layers::Overlay(
		&Global, &Folder, &Memory,
	))
}

use Common::Error::Common as Error_Common;
use serde_json::Value;

use super::LoadFolderLayerForRead::Fn as LoadFolderLayerForRead;
