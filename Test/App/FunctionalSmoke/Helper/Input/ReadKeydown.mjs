/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/ReadKeydown.mjs: Reads the last four recorded keydown events.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/ReadKeydown
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	return cdp.evalFn(() => (window.__landSmokeKeys || []).slice(-4));
};
