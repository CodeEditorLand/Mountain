//! # LibraryMountain::Environment: provider container
//!
//! ## Contract
//!
//! - `MountainEnvironment` implements every provider trait (authentication,
//!   chat, command, comments, configuration, document, file system, watcher,
//!   IPC, keybinding, language features, language model, localization, output,
//!   search, secret, SCM, status bar, storage, synchronization, tasks,
//!   terminal, testing, tree view, UI, webview, window, workspace and extension
//!   management) with `ProviderTraitImplMacro` generating the `Requires<dyn T>`
//!   boilerplate.
//! - `MUST` expose each provider module through its declared path; the module
//!   tree is the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `MountainEnvironment`: dependency injection container implementing all
/// provider traits.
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

/// `CustomEditorProvider`: implements `CustomEditor::Trait`.
pub mod CustomEditorProvider;

/// `DebugProvider`: implements `Debug::Trait`.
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

/// `Keybinding::Trait`: resolves keybinding contributions and chord
/// sequences.
pub mod KeybindingProvider;

/// `LanguageFeatureProviderRegistry`: dispatches LSP-like language features.
pub mod LanguageFeatureProvider;

/// `OutputProvider`: implements `Output::Manager::Trait`.
pub mod OutputProvider;

/// `Search::Trait`: runs workspace-wide text and symbol searches.
pub mod SearchProvider;

/// `SecretProvider`: implements `Secret::Provider::Trait`.
pub mod SecretProvider;

/// `SourceControlManagementProvider`: exposes SCM repository state and actions.
pub mod SourceControlManagementProvider;

/// `StatusBarProvider`: implements `StatusBar::Provider::Trait`.
pub mod StatusBarProvider;

/// `StorageProvider`: implements `Storage::Provider::Trait`.
pub mod StorageProvider;

/// `SynchronizationProvider`: implements `Synchronization::Trait`.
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

/// `TestProvider`: implements `Testing::Trait`.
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

/// `AuthenticationProvider`: implements `Authentication::Trait` over the
/// authentication provider/session registries and the ext-host reverse routes.
pub mod AuthenticationProvider;

/// `ChatProvider`: implements `Chat::Trait` over the MainThread chat and
/// service registries.
pub mod ChatProvider;

/// `CommentsProvider`: implements `Comments::Trait` over the comment
/// controller/thread registries.
pub mod CommentsProvider;

/// `LanguageModelProvider`: implements `LanguageModel::Trait` over the
/// language-model, tool, embedding and ignore-provider registries.
pub mod LanguageModelProvider;

/// `LocalizationProvider`: implements `Localization::Trait` over the
/// localization bundle registry and extension `l10n` directories.
pub mod LocalizationProvider;

/// `TasksProvider`: implements `Tasks::Trait` over the task execution and
/// provider registries.
pub mod TasksProvider;

/// `WindowProvider`: implements `Window::Trait` over the editor, terminal,
/// quick-input, browser-tab, link-presentation and share registries.
pub mod WindowProvider;

/// Shared helpers used across multiple provider implementations.
pub mod Utility;
