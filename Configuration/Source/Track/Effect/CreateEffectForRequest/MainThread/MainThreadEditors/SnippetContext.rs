//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext: document context for snippet variables
//!
//! ## Contract
//!
//! - `MainThreadEditorsSnippetContext`: document context available to snippet
//!   variables, carrying the editor URI used to derive the file name, base name
//!   and directory.
//! - `Struct::FromURI(&str) -> Struct`: derives the file parts from an editor
//!   URI string.
//! - `Struct::Path(&self) -> String`: the path portion of the URI, without a
//!   leading `file://`.
//! - `Struct::FileName(&self) -> String`: the last path segment.
//! - `Struct::FileBaseName(&self) -> String`: the file name without its final
//!   extension.
//! - `Struct::Directory(&self) -> String`: the directory portion of the path.
//! - `Struct::WorkspaceName(&self) -> String`: the last segment of the
//!   directory path.
//!
//! ## Limits
//!
//! - The methods are pure string derivations over the stored URI; they read no
//!   state and never emit.
//! - The context carries no selection, clipboard or language information.
//!
//! Schema index: this file declares the `MainThreadEditorsSnippetContext` and
//! its method modules; the method modules own the `impl` blocks.

/// Document context available to snippet variables.
pub(crate) struct MainThreadEditorsSnippetContext {
	/// Editor URI used to derive the file name, base name and directory.
	URI: String,
}

/// Constructor from an editor URI.
#[path = "SnippetContext/FromURI.rs"]
pub mod FromURI;

/// Path portion of the URI.
#[path = "SnippetContext/Path.rs"]
pub mod Path;

/// Last path segment.
#[path = "SnippetContext/FileName.rs"]
pub mod FileName;

/// File name without its final extension.
#[path = "SnippetContext/FileBaseName.rs"]
pub mod FileBaseName;

/// Directory portion of the path.
#[path = "SnippetContext/Directory.rs"]
pub mod Directory;

/// Last segment of the directory path.
#[path = "SnippetContext/WorkspaceName.rs"]
pub mod WorkspaceName;
