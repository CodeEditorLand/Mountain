//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Domains::Interface: interface domains
//!
//! ## Contract
//!
//! - Declares `Terminal`, `StatusBar`, `UserInterface`, `WindowUI` and
//!   `Webview`, each read from its thin `<Root>/<Name>.rs` router.
//!
//! ## Limits
//!
//! - This router holds no logic; the domain modules own their predicates and
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Terminal effect constructors.
#[path = "../Terminal.rs"]
pub mod Terminal;

/// Status bar effect constructors.
#[path = "../StatusBar.rs"]
pub mod StatusBar;

/// User interface effect constructors.
#[path = "../UserInterface.rs"]
pub mod UserInterface;

/// Window UI effect constructors.
#[path = "../WindowUI.rs"]
pub mod WindowUI;

/// Webview effect constructors.
#[path = "../Webview.rs"]
pub mod Webview;
