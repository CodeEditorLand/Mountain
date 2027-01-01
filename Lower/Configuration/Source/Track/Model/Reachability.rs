//! # Track::Model::Reachability: can an implemented operation actually be reached
//!
//! ## Contract
//!
//! - `Struct`: one operation whose reachability is not the default - its
//!   domain, operation, state (`Shadowed` or `Unresolved`), and the earlier
//!   domain responsible (`By`).
//! - `Fn::Fn(Domains) -> Vec<Struct>`: for every operation of every domain,
//!   reports the earlier non-declining domain that claims it: `True` yields
//!   `Shadowed`, `Unknown` yields `Unresolved`, and `False` is skipped.
//! - `MUST` stop at the first earlier domain that claims the operation without
//!   declining (mechanism: `Earlier` returns on the first match).
//! - `MUST NOT` let a declining domain shadow: a domain with `Declining` true
//!   is skipped even when its predicate is `True` or `Unknown` (mechanism:
//!   `match Each.Declining`).
//! - Refuses to call an unreadable claim reachable: an earlier `Unknown`
//!   predicate that does not decline yields `Unresolved`, not omission
//!   (mechanism: `match` on `Evaluation::PredicateEvaluation`).
//! - `MUST` report only non-reachable answers: an empty list means no shadowing
//!   was found, never that every arm was proven reachable (mechanism: `Fn`
//!   pushes only on `Some` from `Earlier`).
//!
//! ## Limits
//!
//! - Does not resolve a runtime condition; a predicate `Evaluate` cannot decide
//!   is reported `Unresolved`.
//! - Nothing else at this level: `Derive` turns the rows into findings.
//!
//! Implementation detail: `Earlier` is private and used by `Fn` alone.

pub mod Struct;

pub mod Fn;

pub mod Earlier;
