//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Reactor: language-model-state reactor tests
//!
//! ## Contract
//!
//! - `ReactorMainThread` mode: every
//!   `LanguageModelState::FeaturesLanguageModelState` registry field is an
//!   independent `Core::Reactor::Handle::Handle` actor. Each starts empty (or
//!   at 1 for counters) without spawning outside a Tokio runtime.
//! - Tests here run only under `ReactorMainThread`; default-mode parity lives
//!   in `Core::Reactor::Test::DefaultModeCrudParity`.

#[cfg(test)]
mod Test;
