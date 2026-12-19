//! # Generated::TrackModel: the derived dispatch model
//!
//! ## Contract
//!
//! - `Order() -> &'static [&'static str]`: domains in dispatch order; the
//!   first domain whose predicate accepts a method wins.
//! - `Declining(<Name>) -> Option<bool>`: `Some(true)` only for `Shim`,
//!   `Some(false)` for the other named domains, `None` for an unknown name
//!   (mechanism: `match`).
//! - `Predicate(<Name>) -> Option<crate::Track::Predicate::Enum>`: the
//!   predicate one domain's `Matches` states; `None` for an unknown name
//!   (mechanism: `match`).
//! - `Provider(<MethodName>) -> Option<ProviderType::Enum>`: the provider
//!   kind one wire registration name selects; `None` for an unknown name
//!   (mechanism: `match`).
//! - `Finding`, `Realization`, `Delegate`: the proved disagreements,
//!   `FileSystem.Stat` realisations and Cocoon delegation surface.
//! - `MUST NOT` be edited by hand: `Build.rs` regenerates the file from
//!   `Knowledge.redb` (mechanism: generated output).
//!
//! ## Limits
//!
//! - A build-time snapshot; it does not prove the current tree still matches
//!   the model.
//! - Only as current as the last `Build.rs` run.
//! - Lookups are `match` arms or linear scans over fixed tables; no ordering
//!   beyond the listed rows is guaranteed.
//! - `Delegate` call expressions are recorded text, not invoked or type
//!   checked by this module.
//!
//! Cohesive mechanism: the model functions and tables are one derived
//! dispatch model; splitting would break the shared derivation.
use Common::LanguageFeature::DTO::ProviderType;
/// The domains in dispatch order: the first whose predicate accepts a
/// method wins.
pub fn Order() -> &'static [&'static str] {
    &[
        "Shim",
        "FileSystem",
        "Configuration",
        "TreeView",
        "Commands",
        "Terminal",
        "Diagnostics",
        "Documents",
        "FileWatcher",
        "Keybinding",
        "LanguageFeatures",
        "Languages",
        "Search",
        "Storage",
        "StatusBar",
        "UserInterface",
        "WindowUI",
        "Webview",
        "Debug",
        "SCM",
        "Workspace",
        "Secrets",
        "Clipboard",
        "NativeHost",
        "Git",
        "Task",
        "Authentication",
    ]
}
/// Whether one domain may decline a method it claimed.
pub fn Declining(Name: &str) -> Option<bool> {
    match Name {
        "Shim" => Some(true),
        "FileSystem" => Some(false),
        "Configuration" => Some(false),
        "TreeView" => Some(false),
        "Commands" => Some(false),
        "Terminal" => Some(false),
        "Diagnostics" => Some(false),
        "Documents" => Some(false),
        "FileWatcher" => Some(false),
        "Keybinding" => Some(false),
        "LanguageFeatures" => Some(false),
        "Languages" => Some(false),
        "Search" => Some(false),
        "Storage" => Some(false),
        "StatusBar" => Some(false),
        "UserInterface" => Some(false),
        "WindowUI" => Some(false),
        "Webview" => Some(false),
        "Debug" => Some(false),
        "SCM" => Some(false),
        "Workspace" => Some(false),
        "Secrets" => Some(false),
        "Clipboard" => Some(false),
        "NativeHost" => Some(false),
        "Git" => Some(false),
        "Task" => Some(false),
        "Authentication" => Some(false),
        _ => None,
    }
}
/// The predicate one domain's `Matches` states.
pub fn Predicate(Name: &str) -> Option<crate::Track::Predicate::Enum> {
    match Name {
        "Shim" => {
            Some(
                crate::Track::Predicate::Enum::Unsupported(
                    String::from("Gate :: Enabled :: Fn ()"),
                ),
            )
        }
        "FileSystem" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.ReadFile")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.WriteFile")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.ReadDirectory")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.Stat")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.CreateDirectory")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.Delete")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.Rename")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileSystem.Copy")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("openDocument")),
                        crate ::Track::Predicate::Enum::Exact(String::from("readFile")),
                        crate ::Track::Predicate::Enum::Exact(String::from("stat"))
                    ],
                ),
            )
        }
        "Configuration" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("config.get")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("config.update")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Configuration.Inspect")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Configuration.Update"))
                    ],
                ),
            )
        }
        "TreeView" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate ::Track::Predicate::Enum::Prefix(String::from("$tree:")),
                        crate ::Track::Predicate::Enum::Prefix(String::from("tree."))
                    ],
                ),
            )
        }
        "Commands" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("executeCommand")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Command.Execute")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Command.GetAll"))
                    ],
                ),
            )
        }
        "Terminal" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Prefix(String::from("$terminal:")),
                        crate ::Track::Predicate::Enum::Prefix(String::from("Terminal."))
                    ],
                ),
            )
        }
        "Diagnostics" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Diagnostic.Set")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Diagnostic.Clear"))
                    ],
                ),
            )
        }
        "Documents" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Document.Save")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Document.SaveAs"))
                    ],
                ),
            )
        }
        "FileWatcher" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileWatcher.Watch")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileWatcher.Unwatch")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileWatcher.WatchStatus")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileWatcher.Register")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("FileWatcher.Unregister"))
                    ],
                ),
            )
        }
        "Keybinding" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Keybinding.GetResolved"))
                    ],
                ),
            )
        }
        "LanguageFeatures" => {
            Some(
                crate::Track::Predicate::Enum::All(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Prefix(String::from("register_")),
                        crate ::Track::Predicate::Enum::Suffix(String::from("_provider"))
                    ],
                ),
            )
        }
        "Languages" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Languages.GetAll"))
                    ],
                ),
            )
        }
        "Search" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate ::Track::Predicate::Enum::Exact(String::from("findFiles")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("findTextInFiles")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Search.TextSearch"))
                    ],
                ),
            )
        }
        "Storage" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Storage.Get")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Storage.Set")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Storage.GetItems"))
                    ],
                ),
            )
        }
        "StatusBar" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate ::Track::Predicate::Enum::Any(vec![crate
                        ::Track::Predicate::Enum::Prefix(String::from("$statusBar:")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("$setStatusBarMessage"))]),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("$disposeStatusBarMessage"))
                    ],
                ),
            )
        }
        "UserInterface" => {
            Some(crate::Track::Predicate::Enum::Prefix(String::from("UserInterface.")))
        }
        "WindowUI" => {
            Some(crate::Track::Predicate::Enum::Prefix(String::from("Window.")))
        }
        "Webview" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate ::Track::Predicate::Enum::Any(vec![crate
                        ::Track::Predicate::Enum::Exact(String::from("$resolveCustomEditor")),
                        crate
                        ::Track::Predicate::Enum::Prefix(String::from("$webview:"))]),
                        crate ::Track::Predicate::Enum::Prefix(String::from("webview."))
                    ],
                ),
            )
        }
        "Debug" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("debug.dap-response")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Debug.Start")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Debug.RegisterConfigurationProvider")),
                        crate ::Track::Predicate::Enum::Exact(String::from("Debug.Stop"))
                    ],
                ),
            )
        }
        "SCM" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate ::Track::Predicate::Enum::Any(vec![crate
                        ::Track::Predicate::Enum::Exact(String::from("vscode.diff")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("$scm:openDiff"))]),
                        crate ::Track::Predicate::Enum::Prefix(String::from("$scm:"))
                    ],
                ),
            )
        }
        "Workspace" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate ::Track::Predicate::Enum::Exact(String::from("applyEdit")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("showTextDocument")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("$updateWorkspaceFolders")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Workspace.RequestResourceTrust")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Workspace.IsResourceTrusted")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Workspace.Save")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Workspace.SaveAs")),
                        crate ::Track::Predicate::Enum::Exact(String::from("saveAll")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Workspace.SaveAll"))
                    ],
                ),
            )
        }
        "Secrets" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("secrets.get")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("secrets.store")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("secrets.delete"))
                    ],
                ),
            )
        }
        "Clipboard" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Clipboard.Read")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Clipboard.Write"))
                    ],
                ),
            )
        }
        "NativeHost" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("NativeHost.OpenExternal"))
                    ],
                ),
            )
        }
        "Git" => Some(crate::Track::Predicate::Enum::Exact(String::from("$gitExec"))),
        "Task" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Task.Fetch")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Task.Execute")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("terminate_task")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Task.Terminate"))
                    ],
                ),
            )
        }
        "Authentication" => {
            Some(
                crate::Track::Predicate::Enum::Any(
                    vec![
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Authentication.GetSession")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Authentication.GetAccounts")),
                        crate
                        ::Track::Predicate::Enum::Exact(String::from("Authentication.OnSessionsChange"))
                    ],
                ),
            )
        }
        _ => None,
    }
}
/// The provider kind one wire name registers.
pub fn Provider(MethodName: &str) -> Option<ProviderType::Enum> {
    match MethodName {
        "register_hover_provider" => Some(ProviderType::Enum::Hover),
        "register_completion_item_provider" => Some(ProviderType::Enum::Completion),
        "register_definition_provider" => Some(ProviderType::Enum::Definition),
        "register_reference_provider" => Some(ProviderType::Enum::References),
        "register_code_actions_provider" => Some(ProviderType::Enum::CodeAction),
        "register_document_highlight_provider" => {
            Some(ProviderType::Enum::DocumentHighlight)
        }
        "register_document_symbol_provider" => Some(ProviderType::Enum::DocumentSymbol),
        "register_work_space_symbol_provider" => {
            Some(ProviderType::Enum::WorkspaceSymbol)
        }
        "register_rename_provider" => Some(ProviderType::Enum::Rename),
        "register_document_formatting_provider" => {
            Some(ProviderType::Enum::DocumentFormatting)
        }
        "register_document_range_formatting_provider" => {
            Some(ProviderType::Enum::DocumentRangeFormatting)
        }
        "register_on_type_formatting_provider" => {
            Some(ProviderType::Enum::OnTypeFormatting)
        }
        "register_signature_help_provider" => Some(ProviderType::Enum::SignatureHelp),
        "register_code_lens_provider" => Some(ProviderType::Enum::CodeLens),
        "register_folding_range_provider" => Some(ProviderType::Enum::FoldingRange),
        "register_selection_range_provider" => Some(ProviderType::Enum::SelectionRange),
        "register_semantic_tokens_provider" => Some(ProviderType::Enum::SemanticTokens),
        "register_inlay_hints_provider" => Some(ProviderType::Enum::InlayHint),
        "register_type_hierarchy_provider" => Some(ProviderType::Enum::TypeHierarchy),
        "register_call_hierarchy_provider" => Some(ProviderType::Enum::CallHierarchy),
        "register_linked_editing_range_provider" => {
            Some(ProviderType::Enum::LinkedEditingRange)
        }
        "register_document_link_provider" => Some(ProviderType::Enum::DocumentLink),
        "register_color_provider" => Some(ProviderType::Enum::Color),
        "register_implementation_provider" => Some(ProviderType::Enum::Implementation),
        "register_type_definition_provider" => Some(ProviderType::Enum::TypeDefinition),
        "register_declaration_provider" => Some(ProviderType::Enum::Declaration),
        "register_evaluatable_expression_provider" => {
            Some(ProviderType::Enum::EvaluatableExpression)
        }
        "register_inline_values_provider" => Some(ProviderType::Enum::InlineValues),
        "register_inline_completion_item_provider" => {
            Some(ProviderType::Enum::InlineCompletion)
        }
        "register_inline_edit_provider" => Some(ProviderType::Enum::InlineEdit),
        "register_multi_document_highlight_provider" => {
            Some(ProviderType::Enum::MultiDocumentHighlight)
        }
        "register_mapped_edits_provider" => Some(ProviderType::Enum::MappedEdits),
        "register_document_paste_edit_provider" => {
            Some(ProviderType::Enum::DocumentPasteEdit)
        }
        "register_document_drop_edit_provider" => {
            Some(ProviderType::Enum::DocumentDropEdit)
        }
        _ => None,
    }
}
/// The disagreements the derivation could prove, as
/// `(kind, domain, subject)`.
pub fn Finding() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("Unimplemented", "FileSystem", "openDocument"),
        ("Unimplemented", "FileSystem", "readFile"),
        ("Unimplemented", "FileSystem", "stat"),
        ("Unimplemented", "FileWatcher", "FileWatcher.Watch"),
        ("Unimplemented", "FileWatcher", "FileWatcher.Unwatch"),
        ("Unimplemented", "FileWatcher", "FileWatcher.WatchStatus"),
        ("Unclaimed", "StatusBar", "setStatusBarText"),
        ("Unclaimed", "SCM", "git.openChange"),
        ("Unclaimed", "SCM", "git.openFile"),
        ("Unclaimed", "Workspace", "window.revealRange"),
        ("NoLocalCheckObserved", "FileSystem.Stat", "NativeIPC"),
        ("NoLocalCheckObserved", "FileSystem.Stat", "CocoonRPC"),
    ]
}
/// The realisations of `FileSystem.Stat`, as
/// `(name, link policy, authority, representation)`.
pub fn Realization() -> &'static [(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
)] {
    &[
        ("NativeIPC", "InspectLink", "NoLocalCheckObserved", "IStat"),
        ("ManagedIPC", "Unknown", "Unknown", "CommonDTO"),
        ("CocoonRPC", "FollowTarget", "NoLocalCheckObserved", "StatResponse"),
        ("CommonReader", "FollowAndIdentifyLink", "CheckObserved", "CommonDTO"),
    ]
}
/// The delegation surface of the Cocoon service, as
/// `(name, request, response, shape, call)`.
pub fn Delegate() -> &'static [(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
)] {
    &[
        (
            "open_channel_from_mountain",
            "tonic::Streaming < Vine::Generated::Envelope >",
            "Self::OpenChannelFromMountainStream",
            "Special",
            "{ use futures_util::StreamExt ; let ChannelID = NextChannelID.fetch_add(1, Ordering::Relaxed) ; let(OutTx, OutRx) = mpsc::channel::< Vine::Generated::Envelope >(1024) ; let mut StaleChannelIDs : Vec < u64 > = Vec::new() ; let _ = CHANNEL_REGISTRY.scan::< u64,() >(.., | Key, _ | { StaleChannelIDs.push(* Key) ; std::ops::ControlFlow::Continue(()) }) ; for StaleChannelID in StaleChannelIDs { if CHANNEL_REGISTRY.remove(& StaleChannelID).is_some() { dev_log !(\"cocoon\", \"[CocoonService] open_channel_from_mountain channel_id={} \\\n\t\t\t\t\t drains stale channel_id={}\", ChannelID, StaleChannelID) ; } } let _ = CHANNEL_REGISTRY.insert(ChannelID, OutTx.clone()) ; dev_log !(\"cocoon\", \"[CocoonService] open_channel_from_mountain channel_id={}\", ChannelID) ; SpawnChannelReadPump::Fn(self.clone(), ChannelID, request.into_inner(), OutTx ,) ; let OutboundStream = ReceiverStream::new(OutRx).map(| E | Ok(E)) ; Ok(tonic::Response::new(Box::pin(OutboundStream))) }",
        ),
        (
            "process_mountain_request",
            "GenericRequestMsg",
            "GenericResponse",
            "Dispatcher",
            "GenericRequest::Dispatcher::Fn(self, request)",
        ),
        (
            "send_mountain_notification",
            "GenericNotificationMsg",
            "Empty",
            "Dispatcher",
            "GenericNotification::Dispatcher::Fn(self, request)",
        ),
        (
            "cancel_operation",
            "CancelOperationRequest",
            "Empty",
            "Uniform",
            "Initialization::CancelOperation::Fn(self, request.into_inner())",
        ),
        (
            "initial_handshake",
            "Empty",
            "Empty",
            "Uniform",
            "Initialization::InitialHandshake::Fn(self, request.into_inner())",
        ),
        (
            "init_extension_host",
            "InitExtensionHostRequest",
            "Empty",
            "Uniform",
            "Initialization::InitExtensionHost::Fn(self, request.into_inner())",
        ),
        (
            "register_command",
            "RegisterCommandRequest",
            "Empty",
            "Uniform",
            "Command::RegisterCommand::Fn(self, request.into_inner())",
        ),
        (
            "execute_contributed_command",
            "ExecuteCommandRequest",
            "ExecuteCommandResponse",
            "Uniform",
            "Command::ExecuteContributedCommand::Fn(self, request.into_inner())",
        ),
        (
            "unregister_command",
            "UnregisterCommandRequest",
            "Empty",
            "Uniform",
            "Command::UnregisterCommand::Fn(self, request.into_inner())",
        ),
        (
            "register_hover_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterHoverProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_hover",
            "ProvideHoverRequest",
            "ProvideHoverResponse",
            "Uniform",
            "Provider::ProvideHover::Fn(self, request.into_inner())",
        ),
        (
            "register_completion_item_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterCompletionItemProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_completion_items",
            "ProvideCompletionItemsRequest",
            "ProvideCompletionItemsResponse",
            "Uniform",
            "Provider::ProvideCompletionItems::Fn(self, request.into_inner())",
        ),
        (
            "register_definition_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterDefinitionProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_definition",
            "ProvideDefinitionRequest",
            "ProvideDefinitionResponse",
            "Uniform",
            "Provider::ProvideDefinition::Fn(self, request.into_inner())",
        ),
        (
            "register_reference_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterReferenceProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_references",
            "ProvideReferencesRequest",
            "ProvideReferencesResponse",
            "Uniform",
            "Provider::ProvideReferences::Fn(self, request.into_inner())",
        ),
        (
            "register_code_actions_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterCodeActionsProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_code_actions",
            "ProvideCodeActionsRequest",
            "ProvideCodeActionsResponse",
            "Uniform",
            "Provider::ProvideCodeActions::Fn(self, request.into_inner())",
        ),
        (
            "show_text_document",
            "ShowTextDocumentRequest",
            "ShowTextDocumentResponse",
            "Uniform",
            "Window::ShowTextDocument::Fn(self, request.into_inner())",
        ),
        (
            "show_information_message",
            "ShowMessageRequest",
            "ShowMessageResponse",
            "Uniform",
            "Window::ShowInformationMessage::Fn(self, request.into_inner())",
        ),
        (
            "show_warning_message",
            "ShowMessageRequest",
            "ShowMessageResponse",
            "Uniform",
            "Window::ShowWarningMessage::Fn(self, request.into_inner())",
        ),
        (
            "show_error_message",
            "ShowMessageRequest",
            "ShowMessageResponse",
            "Uniform",
            "Window::ShowErrorMessage::Fn(self, request.into_inner())",
        ),
        (
            "create_status_bar_item",
            "CreateStatusBarItemRequest",
            "CreateStatusBarItemResponse",
            "Uniform",
            "Window::CreateStatusBarItem::Fn(self, request.into_inner())",
        ),
        (
            "set_status_bar_text",
            "SetStatusBarTextRequest",
            "Empty",
            "Uniform",
            "Window::SetStatusBarText::Fn(self, request.into_inner())",
        ),
        (
            "create_webview_panel",
            "CreateWebviewPanelRequest",
            "CreateWebviewPanelResponse",
            "Uniform",
            "Window::CreateWebviewPanel::Fn(self, request.into_inner())",
        ),
        (
            "set_webview_html",
            "SetWebviewHtmlRequest",
            "Empty",
            "Uniform",
            "Window::SetWebviewHTML::Fn(self, request.into_inner())",
        ),
        (
            "on_did_receive_message",
            "OnDidReceiveMessageRequest",
            "Empty",
            "Uniform",
            "Window::OnDidReceiveMessage::Fn(self, request.into_inner())",
        ),
        (
            "post_webview_message",
            "PostWebviewMessageRequest",
            "Empty",
            "Uniform",
            "Window::PostWebviewMessage::Fn(self, request.into_inner())",
        ),
        (
            "dispose_webview_panel",
            "DisposeWebviewPanelRequest",
            "Empty",
            "Uniform",
            "Window::DisposeWebviewPanel::Fn(self, request.into_inner())",
        ),
        (
            "read_file",
            "ReadFileRequest",
            "ReadFileResponse",
            "Uniform",
            "FileSystem::ReadFile::Fn(self, request.into_inner())",
        ),
        (
            "write_file",
            "WriteFileRequest",
            "Empty",
            "Uniform",
            "FileSystem::WriteFile::Fn(self, request.into_inner())",
        ),
        (
            "stat",
            "StatRequest",
            "StatResponse",
            "Uniform",
            "FileSystem::Stat::Fn(self, request.into_inner())",
        ),
        (
            "readdir",
            "ReaddirRequest",
            "ReaddirResponse",
            "Uniform",
            "FileSystem::Readdir::Fn(self, request.into_inner())",
        ),
        (
            "watch_file",
            "WatchFileRequest",
            "Empty",
            "Uniform",
            "FileSystem::WatchFile::Fn(self, request.into_inner())",
        ),
        (
            "find_files",
            "FindFilesRequest",
            "FindFilesResponse",
            "Uniform",
            "FileSystem::FindFiles::Fn(self, request.into_inner())",
        ),
        (
            "find_text_in_files",
            "FindTextInFilesRequest",
            "FindTextInFilesResponse",
            "Uniform",
            "FileSystem::FindTextInFiles::Fn(self, request.into_inner())",
        ),
        (
            "delete_file",
            "DeleteFileRequest",
            "Empty",
            "Uniform",
            "FileSystem::DeleteFile::Fn(self, request.into_inner())",
        ),
        (
            "rename_file",
            "RenameFileRequest",
            "Empty",
            "Uniform",
            "FileSystem::RenameFile::Fn(self, request.into_inner())",
        ),
        (
            "copy_file",
            "CopyFileRequest",
            "Empty",
            "Uniform",
            "FileSystem::CopyFile::Fn(self, request.into_inner())",
        ),
        (
            "create_directory",
            "CreateDirectoryRequest",
            "Empty",
            "Uniform",
            "FileSystem::CreateDirectory::Fn(self, request.into_inner())",
        ),
        (
            "open_document",
            "OpenDocumentRequest",
            "OpenDocumentResponse",
            "Uniform",
            "Workspace::OpenDocument::Fn(self, request.into_inner())",
        ),
        (
            "save_all",
            "SaveAllRequest",
            "SaveAllResponse",
            "Uniform",
            "Workspace::SaveAll::Fn(self, request.into_inner())",
        ),
        (
            "apply_edit",
            "ApplyEditRequest",
            "ApplyEditResponse",
            "Uniform",
            "Workspace::ApplyEdit::Fn(self, request.into_inner())",
        ),
        (
            "update_configuration",
            "UpdateConfigurationRequest",
            "Empty",
            "Uniform",
            "Workspace::UpdateConfiguration::Fn(self, request.into_inner())",
        ),
        (
            "update_work_space_folders",
            "UpdateWorkSpaceFoldersRequest",
            "Empty",
            "Uniform",
            "Workspace::UpdateWorkSpaceFolders::Fn(self, request.into_inner())",
        ),
        (
            "open_terminal",
            "OpenTerminalRequest",
            "Empty",
            "Uniform",
            "Terminal::OpenTerminal::Fn(self, request.into_inner())",
        ),
        (
            "terminal_input",
            "TerminalInputRequest",
            "Empty",
            "Uniform",
            "Terminal::TerminalInput::Fn(self, request.into_inner())",
        ),
        (
            "close_terminal",
            "CloseTerminalRequest",
            "Empty",
            "Uniform",
            "Terminal::CloseTerminal::Fn(self, request.into_inner())",
        ),
        (
            "accept_terminal_opened",
            "TerminalOpenedNotification",
            "Empty",
            "Uniform",
            "Terminal::AcceptTerminalOpened::Fn(self, request.into_inner())",
        ),
        (
            "accept_terminal_closed",
            "TerminalClosedNotification",
            "Empty",
            "Uniform",
            "Terminal::AcceptTerminalClosed::Fn(self, request.into_inner())",
        ),
        (
            "accept_terminal_process_id",
            "TerminalProcessIdNotification",
            "Empty",
            "Uniform",
            "Terminal::AcceptTerminalProcessID::Fn(self, request.into_inner())",
        ),
        (
            "accept_terminal_process_data",
            "TerminalDataNotification",
            "Empty",
            "Uniform",
            "Terminal::AcceptTerminalProcessData::Fn(self, request.into_inner())",
        ),
        (
            "resize_terminal",
            "ResizeTerminalRequest",
            "Empty",
            "Uniform",
            "Terminal::ResizeTerminal::Fn(self, request.into_inner())",
        ),
        (
            "register_tree_view_provider",
            "RegisterTreeViewProviderRequest",
            "Empty",
            "Uniform",
            "TreeView::RegisterTreeViewProvider::Fn(self, request.into_inner())",
        ),
        (
            "get_tree_children",
            "GetTreeChildrenRequest",
            "GetTreeChildrenResponse",
            "Uniform",
            "TreeView::GetTreeChildren::Fn(self, request.into_inner())",
        ),
        (
            "register_scm_provider",
            "RegisterScmProviderRequest",
            "Empty",
            "Uniform",
            "SCM::RegisterSCMProvider::Fn(self, request.into_inner())",
        ),
        (
            "update_scm_group",
            "UpdateScmGroupRequest",
            "Empty",
            "Uniform",
            "SCM::UpdateSCMGroup::Fn(self, request.into_inner())",
        ),
        (
            "git_exec",
            "GitExecRequest",
            "GitExecResponse",
            "Uniform",
            "SCM::GitExec::Fn(self, request.into_inner())",
        ),
        (
            "register_debug_adapter",
            "RegisterDebugAdapterRequest",
            "Empty",
            "Uniform",
            "Debug::RegisterDebugAdapter::Fn(self, request.into_inner())",
        ),
        (
            "start_debugging",
            "StartDebuggingRequest",
            "StartDebuggingResponse",
            "Uniform",
            "Debug::StartDebugging::Fn(self, request.into_inner())",
        ),
        (
            "stop_debugging",
            "StopDebuggingRequest",
            "Empty",
            "Uniform",
            "Debug::StopDebugging::Fn(self, request.into_inner())",
        ),
        (
            "participate_in_save",
            "ParticipateInSaveRequest",
            "ParticipateInSaveResponse",
            "Uniform",
            "Save::Fn(self, request.into_inner())",
        ),
        (
            "get_secret",
            "GetSecretRequest",
            "GetSecretResponse",
            "Uniform",
            "Secret::GetSecret::Fn(self, request.into_inner())",
        ),
        (
            "store_secret",
            "StoreSecretRequest",
            "Empty",
            "Uniform",
            "Secret::StoreSecret::Fn(self, request.into_inner())",
        ),
        (
            "delete_secret",
            "DeleteSecretRequest",
            "Empty",
            "Uniform",
            "Secret::DeleteSecret::Fn(self, request.into_inner())",
        ),
        (
            "register_document_highlight_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterDocumentHighlightProvider::Fn(self, request.into_inner() ,)",
        ),
        (
            "provide_document_highlights",
            "ProvideDocumentHighlightsRequest",
            "ProvideDocumentHighlightsResponse",
            "Uniform",
            "Provider::ProvideDocumentHighlights::Fn(self, request.into_inner())",
        ),
        (
            "register_document_symbol_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterDocumentSymbolProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_document_symbols",
            "ProvideDocumentSymbolsRequest",
            "ProvideDocumentSymbolsResponse",
            "Uniform",
            "Provider::ProvideDocumentSymbols::Fn(self, request.into_inner())",
        ),
        (
            "register_work_space_symbol_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterWorkSpaceSymbolProvider::Fn(self, request.into_inner() ,)",
        ),
        (
            "provide_work_space_symbols",
            "ProvideWorkSpaceSymbolsRequest",
            "ProvideWorkSpaceSymbolsResponse",
            "Uniform",
            "Provider::ProvideWorkSpaceSymbols::Fn(self, request.into_inner())",
        ),
        (
            "register_rename_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterRenameProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_rename_edits",
            "ProvideRenameEditsRequest",
            "ProvideRenameEditsResponse",
            "Uniform",
            "Provider::ProvideRenameEdits::Fn(self, request.into_inner())",
        ),
        (
            "register_document_formatting_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterDocumentFormattingProvider::Fn(self, request.into_inner() ,)",
        ),
        (
            "provide_document_formatting",
            "ProvideDocumentFormattingRequest",
            "ProvideDocumentFormattingResponse",
            "Uniform",
            "Provider::ProvideDocumentFormatting::Fn(self, request.into_inner())",
        ),
        (
            "register_document_range_formatting_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterDocumentRangeFormattingProvider::Fn(self, request.into_inner() ,)",
        ),
        (
            "provide_document_range_formatting",
            "ProvideDocumentRangeFormattingRequest",
            "ProvideDocumentRangeFormattingResponse",
            "Uniform",
            "Provider::ProvideDocumentRangeFormatting::Fn(self, request.into_inner())",
        ),
        (
            "register_on_type_formatting_provider",
            "RegisterOnTypeFormattingProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterOnTypeFormattingProvider::Fn(self, request.into_inner() ,)",
        ),
        (
            "provide_on_type_formatting",
            "ProvideOnTypeFormattingRequest",
            "ProvideOnTypeFormattingResponse",
            "Uniform",
            "Provider::ProvideOnTypeFormatting::Fn(self, request.into_inner())",
        ),
        (
            "register_signature_help_provider",
            "RegisterSignatureHelpProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterSignatureHelpProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_signature_help",
            "ProvideSignatureHelpRequest",
            "ProvideSignatureHelpResponse",
            "Uniform",
            "Provider::ProvideSignatureHelp::Fn(self, request.into_inner())",
        ),
        (
            "register_code_lens_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterCodeLensProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_code_lenses",
            "ProvideCodeLensesRequest",
            "ProvideCodeLensesResponse",
            "Uniform",
            "Provider::ProvideCodeLenses::Fn(self, request.into_inner())",
        ),
        (
            "register_folding_range_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterFoldingRangeProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_folding_ranges",
            "ProvideFoldingRangesRequest",
            "ProvideFoldingRangesResponse",
            "Uniform",
            "Provider::ProvideFoldingRanges::Fn(self, request.into_inner())",
        ),
        (
            "register_selection_range_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterSelectionRangeProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_selection_ranges",
            "ProvideSelectionRangesRequest",
            "ProvideSelectionRangesResponse",
            "Uniform",
            "Provider::ProvideSelectionRanges::Fn(self, request.into_inner())",
        ),
        (
            "register_semantic_tokens_provider",
            "RegisterSemanticTokensProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterSemanticTokensProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_semantic_tokens_full",
            "ProvideSemanticTokensRequest",
            "ProvideSemanticTokensResponse",
            "Uniform",
            "Provider::ProvideSemanticTokensFull::Fn(self, request.into_inner())",
        ),
        (
            "register_inlay_hints_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterInlayHintsProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_inlay_hints",
            "ProvideInlayHintsRequest",
            "ProvideInlayHintsResponse",
            "Uniform",
            "Provider::ProvideInlayHints::Fn(self, request.into_inner())",
        ),
        (
            "register_type_hierarchy_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterTypeHierarchyProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_type_hierarchy_supertypes",
            "ProvideTypeHierarchyRequest",
            "ProvideTypeHierarchyResponse",
            "Uniform",
            "Provider::ProvideTypeHierarchySupertypes::Fn(self, request.into_inner())",
        ),
        (
            "provide_type_hierarchy_subtypes",
            "ProvideTypeHierarchyRequest",
            "ProvideTypeHierarchyResponse",
            "Uniform",
            "Provider::ProvideTypeHierarchySubtypes::Fn(self, request.into_inner())",
        ),
        (
            "register_call_hierarchy_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterCallHierarchyProvider::Fn(self, request.into_inner())",
        ),
        (
            "provide_call_hierarchy_incoming_calls",
            "ProvideCallHierarchyRequest",
            "ProvideCallHierarchyResponse",
            "Uniform",
            "Provider::ProvideCallHierarchyIncomingCalls::Fn(self, request.into_inner() ,)",
        ),
        (
            "provide_call_hierarchy_outgoing_calls",
            "ProvideCallHierarchyRequest",
            "ProvideCallHierarchyResponse",
            "Uniform",
            "Provider::ProvideCallHierarchyOutgoingCalls::Fn(self, request.into_inner() ,)",
        ),
        (
            "register_linked_editing_range_provider",
            "RegisterProviderRequest",
            "Empty",
            "Uniform",
            "Provider::RegisterLinkedEditingRangeProvider::Fn(self, request.into_inner() ,)",
        ),
        (
            "provide_linked_editing_ranges",
            "ProvideLinkedEditingRangesRequest",
            "ProvideLinkedEditingRangesResponse",
            "Uniform",
            "Provider::ProvideLinkedEditingRanges::Fn(self, request.into_inner())",
        ),
        (
            "register_inline_completion_item_provider",
            "RegisterProviderRequest",
            "Empty",
            "Special",
            "{ let Inner = request.into_inner() ; let Selector = Inner.language_selector.clone() ; let ExtID = Inner.extension_id.clone() ; self.RegisterProvider(Inner.handle, ProviderType::Enum::InlineCompletion, & Selector, & ExtID ,) ; Ok(Response::new(Empty { })) }",
        ),
        (
            "provide_inline_completion_items",
            "ProvideInlineCompletionRequest",
            "ProvideInlineCompletionResponse",
            "Uniform",
            "Provider::ProvideInlineCompletionItems::Fn(self, request.into_inner())",
        ),
        (
            "show_quick_pick",
            "ShowQuickPickRequest",
            "ShowQuickPickResponse",
            "Uniform",
            "Window::ShowQuickPick::Fn(self, request.into_inner())",
        ),
        (
            "show_input_box",
            "ShowInputBoxRequest",
            "ShowInputBoxResponse",
            "Uniform",
            "Window::ShowInputBox::Fn(self, request.into_inner())",
        ),
        (
            "show_progress",
            "ShowProgressRequest",
            "ShowProgressResponse",
            "Uniform",
            "Window::ShowProgress::Fn(self, request.into_inner())",
        ),
        (
            "report_progress",
            "ReportProgressRequest",
            "Empty",
            "Uniform",
            "Window::ReportProgress::Fn(self, request.into_inner())",
        ),
        (
            "open_external",
            "OpenExternalRequest",
            "Empty",
            "Uniform",
            "Window::OpenExternal::Fn(self, request.into_inner())",
        ),
        (
            "create_output_channel",
            "CreateOutputChannelRequest",
            "CreateOutputChannelResponse",
            "Uniform",
            "Output::CreateOutputChannel::Fn(self, request.into_inner())",
        ),
        (
            "append_output",
            "AppendOutputRequest",
            "Empty",
            "Uniform",
            "Output::AppendOutput::Fn(self, request.into_inner())",
        ),
        (
            "clear_output",
            "ClearOutputRequest",
            "Empty",
            "Uniform",
            "Output::ClearOutput::Fn(self, request.into_inner())",
        ),
        (
            "show_output",
            "ShowOutputRequest",
            "Empty",
            "Uniform",
            "Output::ShowOutput::Fn(self, request.into_inner())",
        ),
        (
            "dispose_output",
            "DisposeOutputRequest",
            "Empty",
            "Uniform",
            "Output::DisposeOutput::Fn(self, request.into_inner())",
        ),
        (
            "register_task_provider",
            "RegisterTaskProviderRequest",
            "Empty",
            "Uniform",
            "Task::RegisterTaskProvider::Fn(self, request.into_inner())",
        ),
        (
            "execute_task",
            "ExecuteTaskRequest",
            "ExecuteTaskResponse",
            "Uniform",
            "Task::ExecuteTask::Fn(self, request.into_inner())",
        ),
        (
            "terminate_task",
            "TerminateTaskRequest",
            "Empty",
            "Uniform",
            "Task::TerminateTask::Fn(self, request.into_inner())",
        ),
        (
            "get_authentication_session",
            "GetAuthenticationSessionRequest",
            "GetAuthenticationSessionResponse",
            "Uniform",
            "Auth::GetAuthenticationSession::Fn(self, request.into_inner())",
        ),
        (
            "register_authentication_provider",
            "RegisterAuthenticationProviderRequest",
            "Empty",
            "Uniform",
            "Auth::RegisterAuthenticationProvider::Fn(self, request.into_inner())",
        ),
        (
            "get_extension",
            "GetExtensionRequest",
            "GetExtensionResponse",
            "Uniform",
            "Extension::GetExtension::Fn(self, request.into_inner())",
        ),
        (
            "get_all_extensions",
            "Empty",
            "GetAllExtensionsResponse",
            "Uniform",
            "Extension::GetAllExtensions::Fn(self, request.into_inner())",
        ),
        (
            "get_configuration",
            "GetConfigurationRequest",
            "GetConfigurationResponse",
            "Uniform",
            "Extension::GetConfiguration::Fn(self, request.into_inner())",
        ),
    ]
}

