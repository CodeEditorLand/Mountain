//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `NotebookState::default()` must be valid outside a Tokio runtime: every
	// registry handle starts with an empty snapshot (and every counter
	// handle at 1), spawning nothing until an async write.
	let State = NotebookState::default();

	assert!(State.Documents.IsEmpty());

	assert!(State.Editors.IsEmpty());

	assert!(State.Kernels.IsEmpty());

	assert!(State.KernelDetectionTasks.IsEmpty());

	assert!(State.KernelSourceActionProviders.IsEmpty());

	assert!(State.KernelSourceActions.IsEmpty());

	assert!(State.Executions.IsEmpty());

	assert!(State.NotebookExecutions.IsEmpty());

	assert!(State.Variables.IsEmpty());

	assert!(State.Serializers.IsEmpty());

	assert!(State.CellStatusBarProviders.IsEmpty());

	assert!(State.CellStatusBarEvents.IsEmpty());

	assert!(State.KernelMessages.IsEmpty());

	assert!(State.RendererMessages.IsEmpty());

	assert!(State.Controllers.IsEmpty());

	assert!(State.Renderers.IsEmpty());

	assert_eq!(State.NextEditorID.Peek(), 1);

	assert_eq!(State.NextDocumentID.Peek(), 1);

	assert_eq!(State.NextMessagingID.Peek(), 1);

	let Aggregate = MainThreadState::default();

	assert!(Aggregate.Notebooks.Documents.IsEmpty());

	assert!(Aggregate.Notebooks.Renderers.IsEmpty());

	assert_eq!(Aggregate.Notebooks.NextEditorID.Peek(), 1);
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::State::CoreStateRow as MainThreadState,
	Features::NotebookState::FeaturesNotebookState as NotebookState,
};
