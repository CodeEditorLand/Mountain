//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Domains: category routers for the effect domains
//!
//! ## Contract
//!
//! - Declares the category routers `Files`, `Workspace`, `Editor`, `Interface`,
//!   `Host` and `Runtime`, which group the 29 domain modules declared through
//!   `#[path]` while each domain router stays at `<Root>/<Name>.rs`.
//! - `MUST` keep each domain router at `<Root>/<Name>.rs`: `Lower::Track`
//!   extracts `<Root>/<Name>/Matches.rs` and `<Root>/<Name>/CreateEffect.rs`
//!   beside it, and the dispatcher macros call `$Module::Matches::Fn` /
//!   `$Module::CreateEffect::Fn::<R>` on the module name.
//!
//! ## Limits
//!
//! - This router holds no logic; `CreateEffectForRequest` re-exports the
//!   category children so the domain names remain at the dispatcher root.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// File system, watcher, document and storage domains.
pub mod Files;

/// Configuration, commands, tree view, workspace, SCM and task domains.
pub mod Workspace;

/// Language features, languages, search, keybinding and diagnostics domains.
pub mod Editor;

/// Terminal, status bar, UI, window and webview domains.
pub mod Interface;

/// Secrets, clipboard, native host, Grove, Git and authentication domains.
pub mod Host;

/// Shim interception and debug domains.
pub mod Runtime;
