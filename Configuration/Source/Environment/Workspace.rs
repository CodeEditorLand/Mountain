//! # LibraryMountain::Environment::Workspace: workspace provider group
//!
//! ## Contract
//!
//! - Declares the `{cat}` provider modules: `CommandProvider`,
//!   `ConfigurationProvider`, `CustomEditorProvider`, `DocumentProvider`,
//!   `FileSystemProvider`, `FileWatcherProvider`, `FileWatcherIgnore`,
//!   `RemoteAuthority`, `WorkspaceProvider`, `SearchProvider`,
//!   `SynchronizationProvider`.
//! - `RemoteAuthority` is the one host remote-authority/name owner (process
//!   environment only); every Mountain consumer reads it instead of parsing
//!   `VSCODE_REMOTE_NAME` itself.
//! - `MUST` keep each provider at its declared module path; the module tree is
//!   the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `Command::Executor::CommandExecutor` provider: executes and manages the
/// command registry.
pub mod CommandProvider;

/// `ConfigurationProvider`: reads, writes, and watches workspace configuration.
pub mod ConfigurationProvider;

/// `CustomEditorProvider`: implements `CustomEditor::ContractCustomEditor`.
pub mod CustomEditorProvider;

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

/// Remote authority and remote name resolution from the host environment.
pub mod RemoteAuthority;

/// `WorkspaceProvider`: implements `Workspace::Provider::Trait` and
/// `Workspace::EditApplier::WorkspaceEditApplier`.
pub mod WorkspaceProvider;

/// `Search::WorkbenchSearch`: runs workspace-wide text and symbol searches.
pub mod SearchProvider;

/// `SynchronizationProvider`: implements
/// `Synchronization::ProjectSynchronization`.
pub mod SynchronizationProvider;
