//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::Output: output channel helpers
//!
//! ## Contract
//!
//! - `OutputChannelFiles::Static`: maps each `output.create` channel id to its
//!   backing file URI.
//! - `OutputChannelOf::Fn(&Value) -> String`: reads the output-channel id from
//!   the named `channelId`/`channel` field or the first positional argument.
//! - `FieldOrAt::Fn(&Value, &str, usize) -> String`: reads a string field from
//!   either a named object or the positional index.
//! - `FileURIText::Fn(&Value) -> Option<String>`: reads a URI-shaped value into
//!   its string form.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the output-channel state and
//!   the parameter readers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Output channel backing-file map.
#[path = "Output/OutputChannelFiles.rs"]
pub mod OutputChannelFiles;

/// Output channel id reader.
#[path = "Output/OutputChannelOf.rs"]
pub mod OutputChannelOf;

/// Named-or-positional string reader.
#[path = "Output/FieldOrAt.rs"]
pub mod FieldOrAt;

/// URI-shaped value reader.
#[path = "Output/FileURIText.rs"]
pub mod FileURIText;
