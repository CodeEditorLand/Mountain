//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner: the single owner of asset materialization session state

/// The single owner of asset materialization session state.
pub(in crate::Tauri::Asset_Proactor) struct Struct {
	pub(in crate::Tauri::Asset_Proactor) Options: Options,

	pub(in crate::Tauri::Asset_Proactor) Operations:
		Option<Operations<Task_Result, String>>,

	pub(in crate::Tauri::Asset_Proactor) Forward_Task:
		Option<tokio::task::JoinHandle<()>>,

	pub(in crate::Tauri::Asset_Proactor) Actor_Slot: Actor_Slot,

	pub(in crate::Tauri::Asset_Proactor) View: Latest<Arc<Snapshot>>,

	pub(in crate::Tauri::Asset_Proactor) Flights: BBTreeMap<RequestKey, Flight>,

	pub(in crate::Tauri::Asset_Proactor) Jobs: BBTreeMap<u64, Job>,

	/// Round-robin queue of live jobs that still have pending file copies.
	pub(in crate::Tauri::Asset_Proactor) Job_Order: VecDeque<u64>,

	pub(in crate::Tauri::Asset_Proactor) Next_Job: u64,

	pub(in crate::Tauri::Asset_Proactor) Generation: u64,

	pub(in crate::Tauri::Asset_Proactor) Ledger: Ring<Record>,

	pub(in crate::Tauri::Asset_Proactor) Job_Ledger: Ring<Job_Record>,

	pub(in crate::Tauri::Asset_Proactor) Counters: Counters,

	pub(in crate::Tauri::Asset_Proactor) Closed: bool,
}

pub mod Report_Of;

pub mod View;

pub mod Job;

pub mod Dispatch;

pub mod Command;

pub mod Completion;

pub mod ImplReactor;

use std::{collections::VecDeque, sync::Arc};

use bbtree::unsync::BBTreeMap;
use ::Reactor::Latest::Latest;
use ::Reactor::Operation::Operations::Operations;
use ::Reactor::RequestSlab::RequestKey;
use ::Reactor::Ring::Ring;

use crate::Tauri::Asset_Proactor::{
	Outcome::{Job_Record::Struct as Job_Record, Record::Struct as Record},
	Session::{
		Actor_Slot::Type as Actor_Slot,
		Flight::Struct as Flight,
		Job::Struct as Job,
		Task_Result::Enum as Task_Result,
	},
	View::{
		Counters::Struct as Counters,
		Options::Struct as Options,
		Snapshot::Struct as Snapshot,
	},
};