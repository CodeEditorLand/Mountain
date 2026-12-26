//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::Test: unit tests

#[cfg(test)]
mod WorkspaceWireIsNullWithoutFolders;

#[cfg(test)]
mod WorkspaceWireCarriesFullWorkspaceShape;

#[cfg(test)]
mod WorkspaceWireIdentifierPrefersConfigurationPath;

#[cfg(test)]
mod WorkspaceWireIdentifierFallsBackToFirstFolderWithoutConfiguration;
