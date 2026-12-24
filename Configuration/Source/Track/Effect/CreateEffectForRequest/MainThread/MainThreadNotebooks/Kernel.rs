//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel: notebook kernel, renderer-message and close helpers
//!
//! ## Contract
//!
//! - `CloseNotebook::Fn(&Arc<ApplicationRunTime>, Value) -> Result<Value, String>`:
//!   evicts a closed document, its editors, its cell and notebook executions,
//!   tells the ext host (`removedDocuments`/`removedEditors`) and emits
//!   `sky://notebook/closed`.
//! - `PostRendererMessage::Fn(&Arc<ApplicationRunTime>, &str, &str, Value) ->
//!   Result<Value, String>`: forwards one renderer message through
//!   `ExtHostNotebookRenderers$postRendererMessage`.
//! - `ProvideKernelSourceActions::Fn`/`ProvideVariables::Fn`: Sky entry points
//!   for kernel source actions and notebook variables.
//! - `PullKernelSourceActions::Fn`/`PullKernelVariables::Fn`: pull helpers that
//!   store results in `Notebooks.KernelSourceActions`/`Notebooks.Variables`.
//! - `NextVariablesRequestID::Static`: monotonic variable request id counter.
//!
//! ## Limits
//!
//! - Helpers read and update `ApplicationState.Feature.MainThread.Notebooks`;
//!   kernel selection and execution remain workbench-owned.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Close-notebook effect.
#[path = "Kernel/CloseNotebook.rs"]
pub mod CloseNotebook;

/// Renderer-to-extension message forwarder.
#[path = "Kernel/PostRendererMessage.rs"]
pub mod PostRendererMessage;

/// Kernel source-action entry point.
#[path = "Kernel/ProvideKernelSourceActions.rs"]
pub mod ProvideKernelSourceActions;

/// Notebook variable entry point.
#[path = "Kernel/ProvideVariables.rs"]
pub mod ProvideVariables;

/// Kernel source-action pull helper.
#[path = "Kernel/PullKernelSourceActions.rs"]
pub mod PullKernelSourceActions;

/// Kernel variable pull helper.
#[path = "Kernel/PullKernelVariables.rs"]
pub mod PullKernelVariables;

/// Variable request id counter.
#[path = "Kernel/NextVariablesRequestID.rs"]
pub mod NextVariablesRequestID;
