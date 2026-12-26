//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::FlushHook: persistence flush hook

use std::{future::Future, pin::Pin, sync::Arc};

/// A persistence hook awaited by `FlushMemento`.
pub type Type =
	Arc<dyn Fn() -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;
