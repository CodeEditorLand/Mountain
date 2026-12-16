//! Terminal environment support for the integrated terminal.
//!
//! Covers shell integration: injecting per-shell startup hooks (bash, zsh,
//! fish) so the workbench receives OSC 633 sequences for command tracking
//! and current-working-directory reporting.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Shell integration script injection — embeds OSC-633 hooks into bash, zsh,
/// and fish startup sequences for command tracking and CWD reporting.
pub mod ShellIntegration;
