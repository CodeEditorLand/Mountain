//! # Mountain::ApplicationState::State::ExtensionState::ProviderRegistration
//!
//! ## What this is
//!
//! Language-provider registration state; callers spell
//! `ProviderRegistration::ProviderRegistration::Registration`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns
//!   registration.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Provider registration container.
pub mod ProviderRegistration;
