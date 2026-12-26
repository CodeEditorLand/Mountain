//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Builtins: built-in matcher and pattern table
//!
//! ## Contract
//!
//! - `NamedMatcher::Fn(&str) -> Option<Value>`: returns the JSON definition of
//!   a VS Code built-in named matcher (`$tsc`, `$tsc-watch`, `$tsgo-watch`,
//!   `$msCompile`, `$lessCompile`, `$gulp-tsc`, `$jshint`, `$jshint-stylish`,
//!   `$eslint-compact`, `$eslint-stylish`, `$go`), with or without the leading
//!   `$`.
//! - `NamedPattern::Fn(&str) -> Option<Value>`: returns the JSON pattern
//!   definition of a VS Code built-in named pattern (`$tsc`, `$msCompile`,
//!   `$gulp-tsc`, `$cpp`, `$csc`, `$vb`, `$lessCompile`, `$jshint`,
//!   `$jshint-stylish`, `$eslint-compact`, `$eslint-stylish`, `$go`).
//!
//! ## Limits
//!
//! - Mirrors the `fillDefaults` tables in VS Code's `problemMatcher.ts` and the
//!   TypeScript extension's `problemPatterns` contribution; a matcher
//!   contributed by another installed extension is not available here (see
//!   `ProblemMatchers::Contributions` for scanned extension manifests).
//! - `$tsc-watch`/`$tsgo-watch` carry their `background` monitor
//!   (`activeOnStart: true` with begin/end patterns).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Built-in named matcher definitions.
#[path = "Builtins/NamedMatcher.rs"]
pub mod NamedMatcher;

/// Built-in named pattern definitions.
#[path = "Builtins/NamedPattern.rs"]
pub mod NamedPattern;
