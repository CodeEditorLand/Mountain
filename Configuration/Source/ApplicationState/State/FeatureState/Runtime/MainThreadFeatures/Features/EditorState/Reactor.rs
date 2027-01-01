//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Reactor: editor-state reactor tests
//!
//! ## Contract
//!
//! - `ReactorMainThread` mode: `EditorState::FeaturesEditorState` fields `Tabs`, `Groups`,
//!   `Insets`, `DecorationTypes`, `TextEditors` and `DiffInformation` are
//!   independent `Core::Reactor::Handle::Handle` actors, and `NextTabID`,
//!   `NextInsetID` and `NextGroupID` are independent
//!   `Core::Reactor::IDCounterHandle::Handle` actors. Each starts empty (or at
//!   1 for counters) without spawning outside a Tokio runtime.
//! - Tests here run only under `ReactorMainThread`; default-mode parity lives
//!   in `Core::Reactor::Test::DefaultModeCrudParity`.

#[cfg(test)]
mod Test;
