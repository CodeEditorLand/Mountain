//! # Mountain::Environment::Terminal: terminal environment
//!
//! ## What this is
//!
//! Terminal environment support: shell integration injecting per-shell
//! startup hooks (bash, zsh, fish) so the workbench receives OSC 633
//! sequences for command tracking and CWD reporting; it declares
//! `ShellIntegration` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `ShellIntegration` owns
//!   injection.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Shell integration script injection — embeds OSC-633 hooks into bash, zsh,
/// and fish startup sequences for command tracking and CWD reporting.
pub mod ShellIntegration;
