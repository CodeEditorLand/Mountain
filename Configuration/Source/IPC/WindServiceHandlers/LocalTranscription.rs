//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription: the local transcription channel
//!
//! ## Contract
//!
//! - Declares the per-wire handlers for the stock `localTranscription` channel:
//!   `getModelStatus`, `importModel`, `start`, `pushAudio`, `stop` and
//!   `cancel`.
//! - `Backend` owns the on-device speech engine contract; Land ships no Foundry
//!   Local native runtime or model engine, so the backend reports the truthful
//!   upstream unavailable state instead of a silent no-op.
//! - `MUST NOT` hold behaviour at this level: each child owns its wire
//!   contract.

/// On-device transcription engine contract.
pub mod Backend;

/// `localTranscription:getModelStatus` handler.
pub mod GetModelStatus;

/// `localTranscription:importModel` handler.
pub mod ImportModel;

/// `localTranscription:start` handler.
pub mod Start;

/// `localTranscription:pushAudio` handler.
pub mod PushAudio;

/// `localTranscription:stop` handler.
pub mod Stop;

/// `localTranscription:cancel` handler.
pub mod Cancel;
