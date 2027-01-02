/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/MenuDump.mjs: Reads the visible menu items through the CDP connection.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/MenuDump
 */

import cdp from "../../Connection/CdpState.mjs";
import pfMenuDump from "../../Page/Workbench/MenuDump.mjs";

export default async () => {
	return cdp.evalFn(pfMenuDump);
};
