//! # Protocol: one operation, as the wire paths actually realise it
//!
//! ## What this is
//!
//! The derivation of an operation's realisations: which files implement it,
//! whether each follows a symbolic link, whether it checks path authority, and
//! which representation it answers with.
//!
//! ## Why it exists
//!
//! `FileSystem.Stat` exists four times in Mountain and the four are not
//! interchangeable: one inspects the link, one follows it, one follows it and
//! identifies it, and one delegates to the provider that does the second. Three
//! of them answer in three different shapes. Nothing in the tree states that
//! matrix, so a change to one of them is invisible to the others. The
//! derivation states it, and a test pins it.
//!
//! ## What it refuses
//!
//! - A merged verdict: each realisation keeps its own link policy and authority
//!   answer, because collapsing them is the defect being guarded against.
//! - An invented policy: a file whose calls this reader cannot classify is
//!   recorded as `Unknown`, not as the common case.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod Delegate;

pub mod Dispatch;

pub mod Capability;

pub mod Channel;

pub mod Codec;

pub mod Contract;

pub mod Encoding;

pub mod Event;

pub mod FileType;

pub mod Feature;

pub mod Literal;

pub mod Policy;

pub mod Priority;

pub mod Realization;

pub mod Service;

pub mod Stat;
