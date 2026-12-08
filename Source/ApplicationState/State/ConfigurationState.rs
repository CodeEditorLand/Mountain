//! Configuration and global-memento storage state. Single child file owns
//! the struct; callers spell `ConfigurationState::ConfigurationState::State`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Configuration state container.
pub mod ConfigurationState;
