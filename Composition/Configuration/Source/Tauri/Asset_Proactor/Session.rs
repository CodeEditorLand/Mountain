//! # MountainComposition::Tauri::Asset_Proactor::Session: single-owner actor state, operation flights and completion forwarding
//!
//! ## Contract
//!
//! - `Task_Result::Enum`: what one admitted `Operations` entry produced
//!   (`Planned`, `Copied`, `Embedded`).
//! - `Flight_Kind::Enum` and `Flight::Struct`: owner metadata of one in-flight
//!   operation (its key, generation and lane); `Flight::Job::Fn` maps it to the
//!   job it belongs to.
//! - `Job::Struct`: one admitted materialization job owned by the session.
//! - `Start_Reply::Enum` and `Start_Reply::Refuse::Fn`: the reply shape of one
//!   admission request.
//! - `Forward::Struct` and `Forward::ImplProactor`: the `Reactor::Actor::Proactor`
//!   that forwards `Operations` completions into the session actor's bounded
//!   mailbox.
//! - `Actor_Slot::Type` and `Slot_Lock::Fn`: the shared actor-handle slot and
//!   its poison-tolerant lock used by startup and shutdown.
//! - `Owner::Struct`: the single owner of asset materialization session state;
//!   its leaves hold the published view (`View`), job settlement (`Job`),
//!   dispatch (`Dispatch`), command admission (`Command`), completion folding
//!   (`Completion`), report assembly (`Report_Of`) and the reactor trait
//!   implementation (`ImplReactor`).
//!
//! ## Limits
//!
//! - One owner mutates all session state; readers only see the published
//!   snapshot. Blocking plan/copy/embed work runs on `Operations`, never on the
//!   actor loop.

pub mod Task_Result;

pub mod Flight_Kind;

pub mod Flight;

pub mod Job;

pub mod Start_Reply;

pub mod Forward;

pub mod Actor_Slot;

pub mod Slot_Lock;

pub mod Owner;
