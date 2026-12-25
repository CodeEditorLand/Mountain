//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Dispatcher::SkyEmitHandlers: notification method table

/// Maps notification method names to their Sky-emit handler functions.
pub(super) static Const:Lazy<HashMap<&'static str, SkyEmitHandler::Type>> =
	Lazy::new(|| {
		HashMap::from([
			(
				"onDidReceiveMessage",
				SkyEmit::OnDidReceiveMessage::Fn as SkyEmitHandler::Type,
			),
			(
				"webview.postMessage",
				SkyEmit::WebviewPostMessage::Fn as SkyEmitHandler::Type,
			),
			(
				"webview.dispose",
				SkyEmit::WebviewDispose::Fn as SkyEmitHandler::Type,
			),
			(
				"progress.start",
				SkyEmit::ProgressStart::Fn as SkyEmitHandler::Type,
			),
			(
				"progress.update",
				SkyEmit::ProgressUpdate::Fn as SkyEmitHandler::Type,
			),
			(
				"progress.complete",
				SkyEmit::ProgressComplete::Fn as SkyEmitHandler::Type,
			),
			("openExternal", SkyEmit::OpenExternal::Fn as SkyEmitHandler::Type),
			(
				"setStatusBarText",
				SkyEmit::SetStatusBarText::Fn as SkyEmitHandler::Type,
			),
			(
				"statusBar.setText",
				SkyEmit::SetStatusBarText::Fn as SkyEmitHandler::Type,
			),
			(
				"disposeStatusBarItem",
				SkyEmit::DisposeStatusBarItem::Fn as SkyEmitHandler::Type,
			),
			(
				"statusBar.dispose",
				SkyEmit::DisposeStatusBarItem::Fn as SkyEmitHandler::Type,
			),
			(
				"output.create",
				SkyEmit::OutputCreate::Fn as SkyEmitHandler::Type,
			),
			(
				"output.append",
				SkyEmit::OutputAppend::Fn as SkyEmitHandler::Type,
			),
			(
				"output.appendLine",
				SkyEmit::OutputAppendLine::Fn as SkyEmitHandler::Type,
			),
			("output.clear", SkyEmit::OutputClear::Fn as SkyEmitHandler::Type),
			("output.show", SkyEmit::OutputShow::Fn as SkyEmitHandler::Type),
			("output.reveal", SkyEmit::OutputShow::Fn as SkyEmitHandler::Type),
			(
				"output.dispose",
				SkyEmit::OutputDispose::Fn as SkyEmitHandler::Type,
			),
			(
				"set_language_configuration",
				SkyEmit::SetLanguageConfiguration::Fn as SkyEmitHandler::Type,
			),
			("tree.refresh", SkyEmit::TreeRefresh::Fn as SkyEmitHandler::Type),
			(
				"markers.change",
				SkyEmit::MarkersChange::Fn as SkyEmitHandler::Type,
			),
			(
				"language.markers.change",
				SkyEmit::MarkersChange::Fn as SkyEmitHandler::Type,
			),
			(
				"window.showMessage",
				SkyEmit::WindowShowMessage::Fn as SkyEmitHandler::Type,
			),
			(
				"task.completed",
				SkyEmit::TaskCompleted::Fn as SkyEmitHandler::Type,
			),
			(
				"tasks.completed",
				SkyEmit::TaskCompleted::Fn as SkyEmitHandler::Type,
			),
			(
				"languageClient.status",
				SkyEmit::LanguageServerStatus::Fn as SkyEmitHandler::Type,
			),
			(
				"languageServer.status",
				SkyEmit::LanguageServerStatus::Fn as SkyEmitHandler::Type,
			),
			(
				"security.incident",
				SkyEmit::SecurityIncident::Fn as SkyEmitHandler::Type,
			),
			(
				"output.replace",
				SkyEmit::OutputReplace::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.create",
				SkyEmit::OutputCreate::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.append",
				SkyEmit::OutputAppend::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.appendLine",
				SkyEmit::OutputAppendLine::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.clear",
				SkyEmit::OutputClear::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.replace",
				SkyEmit::OutputReplace::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.show",
				SkyEmit::OutputShow::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.hide",
				SkyEmit::OutputHide::Fn as SkyEmitHandler::Type,
			),
			(
				"outputChannel.dispose",
				SkyEmit::OutputDispose::Fn as SkyEmitHandler::Type,
			),
			(
				"statusBar.message",
				SkyEmit::StatusBarMessage::Fn as SkyEmitHandler::Type,
			),
			(
				"progress.report",
				SkyEmit::ProgressReport::Fn as SkyEmitHandler::Type,
			),
			("progress.end", SkyEmit::ProgressEnd::Fn as SkyEmitHandler::Type),
		])
	});

use std::collections::HashMap;

use once_cell::sync::Lazy;

use super::{super::SkyEmit, SkyEmitHandler};
