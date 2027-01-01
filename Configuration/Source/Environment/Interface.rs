//! # LibraryMountain::Environment::Interface: interface provider group
//!
//! ## Contract
//!
//! - Declares the `{cat}` provider modules: `StatusBarProvider`,
//!   `OutputProvider`, `UserInterfaceProvider`, `WebviewProvider`,
//!   `TreeViewProvider`, `WindowProvider`.
//! - `MUST` keep each provider at its declared module path; the module tree is
//!   the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `StatusBarProvider`: implements `StatusBar::Provider::Trait`.
pub mod StatusBarProvider;

/// `OutputProvider`: implements `Output::Manager::OutputManagerTrait`.
pub mod OutputProvider;

/// `UserInterfaceProvider`: drives quick-pick, input-box, and notification UI.
pub mod UserInterfaceProvider;

/// `WebviewProvider`: implements `Webview::Provider::Trait`.
pub mod WebviewProvider;

/// `TreeViewProvider`: implements `TreeView::Provider::Trait`.
pub mod TreeViewProvider;

/// `WindowProvider`: implements `Window::SurfaceWindow` over the editor, terminal,
/// quick-input, browser-tab, link-presentation and share registries.
pub mod WindowProvider;
