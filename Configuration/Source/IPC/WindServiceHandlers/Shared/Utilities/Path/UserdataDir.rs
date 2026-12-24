//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir: userdata base
//!
//! ## Contract
//!
//! - `Base` holds the `OnceLock<String>` userdata base; `Get` reads it with a
//!   platform fallback, `Set` writes it once, and `Initialized` holds the
//!   `AtomicBool` flag that `Ensure` swaps to run the first-access scaffolding
//!   once.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the state and
//!   its operations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The cached userdata base directory slot.
pub mod Base;

/// Creates the userdata directories and default files once.
pub mod Ensure;

/// Returns the userdata base directory.
pub mod Get;

/// The first-access scaffolding flag.
pub mod Initialized;

/// Sets the userdata base directory once.
pub mod Set;
