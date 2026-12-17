//! # Mountain::Environment: provider container
//!
//! ## What this is
//!
//! Dependency injection container exposing all Mountain providers through
//! trait-based `Requires<T>` lookups: `MountainEnvironment` implements every
//! provider trait (command, configuration, document, file system, watcher, IPC,
//! keybinding, language features, output, search, secret, SCM, status bar,
//! storage, synchronization, terminal, testing, tree view, UI, webview,
//! workspace, extension management) with `ProviderTraitImplMacro` generating
//! the boilerplate.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   provider.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Main dependency injection container struct implementing all provider traits.
pub mod MountainEnvironment;

/// Declarative macro that generates `Requires<dyn T>` impl blocks
/// for each provider trait on `MountainEnvironment`. Invoked as
/// `impl_provider!(Command::Executor::Trait)` from the parent file.
pub mod ProviderTraitImplMacro;

/// `Command::Executor::Trait` provider: executes and manages the command
/// registry.
pub mod CommandProvider;

/// `ConfigurationProvider`: reads, writes, and watches workspace configuration.
pub mod ConfigurationProvider;

/// `CustomEditorProvider`: implements `CustomEditor::Provider::Trait`.
pub mod CustomEditorProvider;

/// `DebugProvider`: implements `Debug::Service::Trait`.
pub mod DebugProvider;

/// `DiagnosticProvider`: implements `Diagnostic::Manager::Trait`.
pub mod DiagnosticProvider;

/// `DocumentProvider`: implements `Document::Provider::Trait`.
pub mod DocumentProvider;

/// `FileSystemReader`/`Writer`: async file-system read and write operations.
pub mod FileSystemProvider;

/// `FileWatcher`: registers file-system watch patterns and delivers change
/// events.
pub mod FileWatcherProvider;

/// Server-side path ignore filter applied before file-watcher events
/// cross the Mountain→Cocoon IPC boundary.
pub mod FileWatcherIgnore;

/// `IPCProvider`: implements `IPC::Provider::Trait`.
pub mod IPCProvider;

/// `Keybinding::Provider::Trait`: resolves keybinding contributions and chord
/// sequences.
pub mod KeybindingProvider;

/// `LanguageFeatureProviderRegistry`: dispatches LSP-like language features.
pub mod LanguageFeatureProvider;

/// `OutputProvider`: implements `Output::Manager::Trait`.
pub mod OutputProvider;

/// `Search::Provider::Trait`: runs workspace-wide text and symbol searches.
pub mod SearchProvider;

/// `SecretProvider`: implements `Secret::Provider::Trait`.
/// store.
pub mod SecretProvider;

/// `SourceControlManagementProvider`: exposes SCM repository state and actions.
pub mod SourceControlManagementProvider;

/// `StatusBarProvider`: implements `StatusBar::Provider::Trait`.
pub mod StatusBarProvider;

/// `StorageProvider`: implements `Storage::Provider::Trait`.
pub mod StorageProvider;

/// `SynchronizationProvider`: implements `Synchronization::Provider::Trait`.
pub mod SynchronizationProvider;

/// `TerminalEnvironmentCollection`: per-extension env-var mutations applied at
/// every PTY spawn. Backed by VS Code's `EnvironmentVariableCollection`
/// API. See `ActivateExtension.ts` for the wire calls and
/// `TerminalProvider.rs` for the spawn-time application point.
pub mod TerminalEnvironmentCollection;

/// `Terminal::Provider::Trait`: creates and manages integrated terminal
/// instances.
pub mod TerminalProvider;

/// Terminal sub-modules: shell integration injection and related utilities.
pub mod Terminal;

/// `TestProvider`: implements `Testing::Controller::Trait`.
pub mod TestProvider;

/// `TreeViewProvider`: implements `TreeView::Provider::Trait`.
pub mod TreeViewProvider;

/// `UserInterfaceProvider`: drives quick-pick, input-box, and notification UI.
pub mod UserInterfaceProvider;

/// `WebviewProvider`: implements `Webview::Provider::Trait`.
pub mod WebviewProvider;

/// `WorkspaceProvider`: implements `Workspace::Provider::Trait` and
/// `Workspace::EditApplier::Trait`.
pub mod WorkspaceProvider;

/// Shared helpers used across multiple provider implementations.
pub mod Utility;
