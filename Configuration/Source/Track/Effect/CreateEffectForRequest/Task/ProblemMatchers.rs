//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers: task problem-matcher engine
//!
//! ## Contract
//!
//! - `Severity::Enum`: `Error`, `Warning` and `Info` with VS Code capture-text
//!   parsing (`error`/`err`/`E`, `warning`/`warn`/`W`,
//!   `info`/`hint`/`note`/`I`) and marker-severity mapping (`8`/`4`/`2`).
//! - `Pattern::Struct`: one compiled problem pattern with its capture-group
//!   indices (`file`, `location`, `line`, `column`, `endLine`, `endColumn`,
//!   `severity`, `code`, `message`), `loop` and `kind: "file"` flags. Single
//!   inline patterns apply VS Code's defaults (`file: 1`, `line: 2`, `column:
//!   3`, `message: 0`; `file: 1`, `message: 0` when `location` or `kind:
//!   "file"` is present); multi-line and named patterns keep only their
//!   explicit fields.
//! - `Matcher::Struct`: a resolved matcher definition (`owner`, `name`,
//!   `source`, default `severity`, compiled `patterns`). `Resolve` accepts a
//!   named matcher string (`$tsc`), an inline object, or an inline object with
//!   `base` and/or a `pattern` string/object/array reference.
//! - `Builtins::NamedMatcher::Fn` / `Builtins::NamedPattern::Fn`: the built-in
//!   matcher and pattern table VS Code ships in `problemMatcher.ts` and the
//!   TypeScript extension (`tsc`, `tsc-watch`, `tsgo-watch`, `msCompile`,
//!   `lessCompile`, `gulp-tsc`, `jshint`, `jshint-stylish`, `eslint-compact`,
//!   `eslint-stylish`, `go` and the named patterns `cpp`, `csc`, `vb`).
//! - `ResolveAll::Fn(&[Value], &str) -> Vec<Matcher::Struct>`: resolves every
//!   declared matcher at spawn, logging and skipping invalid or unknown
//!   definitions. An empty input yields an empty engine.
//! - `Engine::Struct`: per-run streaming engine. `PushLine(&str)` feeds one
//!   stdout/stderr line through every matcher (single-line and sequential
//!   multi-line state machines, including the looped last pattern) and
//!   accumulates `Problem::Struct` markers. `HasErrors()` is true once any
//!   emitted problem has severity `Error`. `Report()` serializes `{ hasErrors,
//!   matchers, problems }`.
//!
//! ## Limits
//!
//! - `background`/`watching` matcher phases are not tracked; every line is
//!   scanned as a candidate problem.
//! - `applyTo` and `fileLocation` are stored only implicitly: captured file
//!   text is reported verbatim and is not resolved against the workspace or
//!   filtered by open/closed documents.
//! - Extension-contributed named matchers/patterns are not available (Land does
//!   not run the `problemMatchers`/`problemPatterns` extension-point handlers);
//!   only the built-in table resolves by name.
//! - JavaScript-only regex features unsupported by the Rust `regex` crate
//!   (backreferences, look-around) make that pattern invalid and the matcher is
//!   skipped with a warning.
//! - Capture groups that did not participate in a match are ignored rather than
//!   appended as `undefined`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Problem severity classification.
#[path = "ProblemMatchers/Severity.rs"]
pub mod Severity;

/// Accumulated capture data for one in-flight problem.
#[path = "ProblemMatchers/Data.rs"]
pub mod Data;

/// Compiled problem pattern.
#[path = "ProblemMatchers/Pattern.rs"]
pub mod Pattern;

/// Resolved problem matcher definition.
#[path = "ProblemMatchers/Matcher.rs"]
pub mod Matcher;

/// Emitted problem marker.
#[path = "ProblemMatchers/Problem.rs"]
pub mod Problem;

/// Streaming per-run matcher engine.
#[path = "ProblemMatchers/Engine.rs"]
pub mod Engine;

/// Built-in matcher and pattern table.
#[path = "ProblemMatchers/Builtins.rs"]
pub mod Builtins;

/// Matcher-list resolver.
#[path = "ProblemMatchers/ResolveAll.rs"]
pub mod ResolveAll;

#[cfg(test)]
#[path = "ProblemMatchers/Test.rs"]
mod Test;
