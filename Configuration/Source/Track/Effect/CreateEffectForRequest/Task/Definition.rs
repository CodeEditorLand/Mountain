//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition: task definition parsing helpers
//!
//! ## Contract
//!
//! - `TaskSpec::Struct`: a task definition flattened into what a local process
//!   spawn needs.
//! - `StringValue::Fn`, `StringList::Fn`, `SourceLabel::Fn`: payload field
//!   readers for strings, `{ value }` DTOs, string arrays and source labels.
//! - `ParseTask::Fn(&Value, u64) -> Option<TaskSpec::Struct>`: extracts a
//!   spawnable task from the `Task.Execute` payload, or `None` when the task
//!   must be delegated to Cocoon.
//! - `QuoteArg::Fn(&str) -> String` and `ShellLine::Fn(&TaskSpec::Struct) ->
//!   String`: best-effort argument quoting and shell command formatting.
//! - `TaskTypeName::Fn(&Value) -> String`: reads the task type from a task or
//!   handle DTO.
//!
//! ## Limits
//!
//! - Does not validate the filter, task or execution payloads.
//! - Shell tasks join `args` with best-effort quoting; Windows `cmd.exe`
//!   escaping of embedded quotes is not exact.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Flattened local-process task definition.
pub mod TaskSpec;

/// String or `{ value }` reader.
pub mod StringValue;

/// String array reader.
pub mod StringList;

/// Source label reader.
pub mod SourceLabel;

/// Spawnable task parser.
pub mod ParseTask;

/// Shell argument quoter.
pub mod QuoteArg;

/// Shell command line builder.
pub mod ShellLine;

/// Task type reader.
pub mod TaskTypeName;
