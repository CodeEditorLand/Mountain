//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Dispatcher::SkyEmitHandlers: notification method table

/// Maps notification method names to their Sky-emit handler functions.
pub(super) static Const:Lazy<BBTreeMap<&'static str, SkyEmitHandler::DispatcherSkyEmitHandler>> =
	Lazy::new(|| {
		BBTreeMap::from([
			(
				"onDidReceiveMessage",

				SkyEmit::OnDidReceiveMessage::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"webview.postMessage",

				SkyEmit::WebviewPostMessage::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"webview.dispose",

				SkyEmit::WebviewDispose::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"progress.start",

				SkyEmit::ProgressStart::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"progress.update",

				SkyEmit::ProgressUpdate::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"progress.complete",

				SkyEmit::ProgressComplete::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			("openExternal", SkyEmit::OpenExternal::Fn as SkyEmitHandler::DispatcherSkyEmitHandler),

			(
				"setStatusBarText",

				SkyEmit::SetStatusBarText::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"statusBar.setText",

				SkyEmit::SetStatusBarText::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"disposeStatusBarItem",

				SkyEmit::DisposeStatusBarItem::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"statusBar.dispose",

				SkyEmit::DisposeStatusBarItem::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"output.create",

				SkyEmit::OutputCreate::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"output.append",

				SkyEmit::OutputAppend::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"output.appendLine",

				SkyEmit::OutputAppendLine::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			("output.clear", SkyEmit::OutputClear::Fn as SkyEmitHandler::DispatcherSkyEmitHandler),

			#[cfg(not(feature = "ReactorOutput"))]
			("output.show", SkyEmit::OutputShow::Fn as SkyEmitHandler::DispatcherSkyEmitHandler),

			#[cfg(not(feature = "ReactorOutput"))]
			("output.reveal", SkyEmit::OutputShow::Fn as SkyEmitHandler::DispatcherSkyEmitHandler),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"output.dispose",

				SkyEmit::OutputDispose::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"set_language_configuration",

				SkyEmit::SetLanguageConfiguration::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			("tree.refresh", SkyEmit::TreeRefresh::Fn as SkyEmitHandler::DispatcherSkyEmitHandler),

			(
				"markers.change",

				SkyEmit::MarkersChange::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"language.markers.change",

				SkyEmit::MarkersChange::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"window.showMessage",

				SkyEmit::WindowShowMessage::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorTasks"))]
			(
				"task.completed",

				SkyEmit::TaskCompleted::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorTasks"))]
			(
				"tasks.completed",

				SkyEmit::TaskCompleted::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"languageClient.status",

				SkyEmit::LanguageServerStatus::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"languageServer.status",

				SkyEmit::LanguageServerStatus::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"security.incident",

				SkyEmit::SecurityIncident::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"output.replace",

				SkyEmit::OutputReplace::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.create",

				SkyEmit::OutputCreate::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.append",

				SkyEmit::OutputAppend::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.appendLine",

				SkyEmit::OutputAppendLine::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.clear",

				SkyEmit::OutputClear::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.replace",

				SkyEmit::OutputReplace::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.show",

				SkyEmit::OutputShow::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.hide",

				SkyEmit::OutputHide::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			#[cfg(not(feature = "ReactorOutput"))]
			(
				"outputChannel.dispose",

				SkyEmit::OutputDispose::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"statusBar.message",

				SkyEmit::StatusBarMessage::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			(
				"progress.report",

				SkyEmit::ProgressReport::Fn as SkyEmitHandler::DispatcherSkyEmitHandler,
			),

			("progress.end", SkyEmit::ProgressEnd::Fn as SkyEmitHandler::DispatcherSkyEmitHandler),
		])
	});

/// `ReactorOutput` mode: awaits the output-channel emits that are `async fn`
/// under the feature and reports whether `Method` named one of them.
#[cfg(feature = "ReactorOutput")]
pub(super) async fn DispatchOutputAsync(
	Method:&str,

	Params:&Value,

	Environment:&MountainEnvironment,
) -> bool {

	match Method {
		"output.create" | "outputChannel.create" => {
			SkyEmit::OutputCreate::Fn(Params.clone(), Environment).await;
		},

		"output.append" | "outputChannel.append" => {
			SkyEmit::OutputAppend::Fn(Params.clone(), Environment).await;
		},

		"output.appendLine" | "outputChannel.appendLine" => {
			SkyEmit::OutputAppendLine::Fn(Params.clone(), Environment).await;
		},

		"output.clear" | "outputChannel.clear" => {
			SkyEmit::OutputClear::Fn(Params.clone(), Environment).await;
		},

		"output.show" | "output.reveal" | "outputChannel.show" => {
			SkyEmit::OutputShow::Fn(Params.clone(), Environment).await;
		},

		"output.dispose" | "outputChannel.dispose" => {
			SkyEmit::OutputDispose::Fn(Params.clone(), Environment).await;
		},

		"output.replace" | "outputChannel.replace" => {
			SkyEmit::OutputReplace::Fn(Params.clone(), Environment).await;
		},

		"outputChannel.hide" => {
			SkyEmit::OutputHide::Fn(Params.clone(), Environment).await;
		},

		_ => return false,
	}

	true
}


use once_cell::sync::Lazy;

#[cfg(feature = "ReactorOutput")]
use serde_json::Value;

#[cfg(feature = "ReactorOutput")]
use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::{super::SkyEmit, SkyEmitHandler};

use bbtree::unsync::BBTreeMap;
