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
//!   `source`, default `severity`, compiled `patterns`, optional
//!   `background`/`watching` monitor). `Resolve` accepts a named matcher string
//!   (`$tsc`), an inline object, or an inline object with `base` and/or a
//!   `pattern` string/object/array reference.
//! - `Builtins::NamedMatcher::Fn` / `Builtins::NamedPattern::Fn`: the built-in
//!   matcher and pattern table VS Code ships in `problemMatcher.ts` and the
//!   TypeScript extension (`tsc`, `tsc-watch`, `tsgo-watch`, `msCompile`,
//!   `lessCompile`, `gulp-tsc`, `jshint`, `jshint-stylish`, `eslint-compact`,
//!   `eslint-stylish`, `go` and the named patterns `cpp`, `csc`, `vb`).
//! - `Contributions::Struct::FromContributes(&[Value]) -> Struct`: collects
//!   extension-contributed named `problemMatchers` and `problemPatterns` from
//!   extension manifest `contributes` objects. Contributed definitions override
//!   built-in names (last writer wins) and may use `base` and `pattern`
//!   references to other contributed or built-in names.
//! - `ResolveAll::With(&[Value], &str, &Contributions::Struct)`: resolves
//!   declarations against the built-in table plus extension contributions;
//!   `ResolveAll::Fn` keeps the built-in-only behaviour.
//! - `ResolveAll::Fn(&[Value], &str) -> Vec<Matcher::Struct>`: resolves every
//!   declared matcher at spawn, logging and skipping invalid or unknown
//!   definitions. An empty input yields an empty engine.
//! - `Engine::Struct`: per-run streaming engine. `PushLine(&str)` feeds one
//!   stdout/stderr line through every matcher (single-line and sequential
//!   multi-line state machines, including the looped last pattern) and
//!   accumulates `Problem::Struct` markers. `HasErrors()` is true once any
//!   emitted problem has severity `Error`. `Report()` serializes `{ hasErrors,
//!   matchers, problems }`.
//! - `Watching::Struct`: a matcher's background/watching monitor
//!   (`activeOnStart`, compiled `beginsPattern`/`endsPattern`). The engine
//!   tracks each watching matcher's active phase: a line that transitions a
//!   matcher inactive->active (begin) or active->inactive (end) is consumed and
//!   not scanned as a problem candidate, matching VS Code's
//!   `WatchingProblemCollector`. `Report()` adds `active` to each watching
//!   matcher's stored definition.
//! - `Watching::Transition`: one begin/end phase transition emitted by the
//!   engine (owner, kind and the optional captured `file` group).
//!   `Engine::DrainWatching()` returns the transitions accumulated since the
//!   last drain so the task publisher can clean previously published markers
//!   for the captured file (or every marker of the owner when no file was
//!   captured), matching VS Code's `WatchingProblemCollector`. `ClearProblems`
//!   removes the cleaned markers from the engine's accumulated report.
//! - `FileLocation::Enum` and `ApplyTo::Enum`: the matcher `fileLocation` and
//!   `applyTo` settings are parsed from the matcher object (inherited from
//!   `base`), carried on each emitted problem and serialized in the resolved
//!   definition report. The diagnostics publisher resolves captured paths
//!   according to `fileLocation` and filters publication by `applyTo`.
//!
//! ## Limits
//!
//! - Extension-contributed named matchers/patterns resolve only when the caller
//!   supplies the scanned manifests' `contributes` values; this module does not
//!   read extension directories itself.
//! - A watching matcher's inactive phase still scans problem patterns; only the
//!   begin/end transition lines are consumed. Marker cleanup is performed by
//!   the caller draining `Engine::DrainWatching()` and publishing empty marker
//!   lists; the engine itself never touches diagnostics.
//! - `fileLocation: "search"` resolves like `autoDetect` (no workspace search).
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

/// Extension-contributed named matcher and pattern table.
#[path = "ProblemMatchers/Contributions.rs"]
pub mod Contributions;

/// Background/watching matcher phase definitions.
#[path = "ProblemMatchers/Watching.rs"]
pub mod Watching;

/// Captured file path resolution mode.
#[path = "ProblemMatchers/FileLocation.rs"]
pub mod FileLocation;

/// Marker publication scope.
#[path = "ProblemMatchers/ApplyTo.rs"]
pub mod ApplyTo;

/// Matcher-list resolver.
#[path = "ProblemMatchers/ResolveAll.rs"]
pub mod ResolveAll;

#[cfg(test)]
#[path = "ProblemMatchers/Test.rs"]
mod Test;
