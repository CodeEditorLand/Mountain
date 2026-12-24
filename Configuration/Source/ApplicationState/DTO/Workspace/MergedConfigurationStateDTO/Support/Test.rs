//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::Test: unit tests

#[cfg(test)]
mod SetValueWritesNestedLeafAndKeepsParent;

#[cfg(test)]
mod SetValueReplacesScalarIntermediateWithObject;

#[cfg(test)]
mod SetValueRejectsEmptyPath;
