//! # Protocol::Delegation::Stat: the two realisations of `FileSystem.Stat`
//!
//! ## Contract
//!
//! - `Sources::Const`: the two files, by realisation name.
//! - `Subject::Const`: the function each realisation's policy is read from.
//! - `Fn::Fn(Root) -> Result<Vec<Realization::DelegationRealization>,
//!   Vec<String>>`: reads each file in `Sources::Const`, collects the path
//!   segments named in its `Subject::Const` function (or the whole file when
//!   `Subject::Const` names none), and classifies its link policy, authority
//!   check and representation.
//! - `MUST` classify from observed segment names only; `CheckObserved` states
//!   that `PathSecurity` appears in the body, not that it dominates every path
//!   to the metadata call (mechanism: `match` on a `BBTreeSet`).
//! - Refuses an unreadable file, or a named subject function that is absent, by
//!   returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A syntactic observation, not control-flow proof: presence of a call is the
//!   whole evidence.
//! - `Link` is `Unknown` when neither `metadata` nor `symlink_metadata` nor
//!   `StatFile` is named, and `Authority` is `Unknown` whenever `Link` is.
//!
//! Implementation detail: `Subject`, `Body`, `Method`, `Everything`, `Names`
//! and `Found` are private and used by `Fn` alone.

pub mod Sources;

pub mod Subject;

pub mod Fn;

pub mod Read;

pub mod Found;
