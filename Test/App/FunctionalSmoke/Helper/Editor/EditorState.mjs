/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Editor/EditorState.mjs: Reads editor state through the CDP connection.
 *
 * @module Test/App/FunctionalSmoke/Helper/Editor/EditorState
 */

import cdp from "../../Connection/CdpState.mjs";
import pfEditorState from "../../Page/Editor/EditorState.mjs";

export default async () => {
	return cdp.evalFn(pfEditorState);
};
