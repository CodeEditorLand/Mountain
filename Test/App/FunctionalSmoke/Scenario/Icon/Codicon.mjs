/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Icon/Codicon.mjs: Scenario body for icons.codicon: Codicon font loaded, codicon DOM rendered and codicon.ttf fetched.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Icon/Codicon
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";

export default async () => {
	const ic = await repl.snap("icons", 15000);
	if (!ic.ok)
		throw new Error(
			"icons snapshot failed: " + JSON.stringify(ic.error),
		);
	const i = ic.json;
	const faces = (i.font?.faces || []).filter((f) =>
		/codicon/i.test(f.family || ""),
	);
	const snapAssets = i.assets || [];
	const snapTtf = snapAssets.find(
		(a) =>
			/codicon\.ttf/i.test(a.url || "") ||
			/codicon\.ttf/i.test(a.name || ""),
	);
	const snapCSS = snapAssets.filter((a) =>
		/codicon.*\.css/i.test(a.url || a.name || ""),
	);
	// The `icons` snapshot's assets list comes from performance resource entries. Builds that inject the
	// @font-face rule inline (no <link href> for codicon.css) can have an empty assets list even though the
	// font is loaded and rendered. Probe the live page instead: stylesheet links, performance entries,
	// CSSFontFaceRule src, computed ::before glyph, and a direct same-origin fetch of codicon.ttf.
	const page = cdp
		? await cdp.evalFn(async () => {
				const out = {
					check: document.fonts.check("16px codicon"),
					codicons: document.querySelectorAll(".codicon").length,
					cssFetch: null,
					cssURL: null,
					faceRules: [],
					glyph: null,
					links: [
						...document.querySelectorAll(
							'link[rel="stylesheet"]',
						),
					]
						.map((l) => l.href)
						.filter((h) => /codicon/i.test(h)),
					loaded: [...document.fonts]
						.filter((f) => /codicon/i.test(f.family))
						.map((f) => ({
							family: f.family,
							status: f.status,
						})),
					origin: location.origin,
					perf: performance
						.getEntriesByType("resource")
						.map((e) => ({
							decodedBodySize: e.decodedBodySize || 0,
							initiatorType: e.initiatorType,
							name: e.name,
							responseStatus: e.responseStatus || 0,
							transferSize: e.transferSize || 0,
						}))
						.filter((e) => /codicon/i.test(e.name)),
					ttfFetch: null,
					ttfURL: null,
				};
				for (const s of [...document.styleSheets]) {
					try {
						for (const rule of [...s.cssRules]) {
							if (
								rule.constructor &&
								rule.constructor.name ===
									"CSSFontFaceRule" &&
								/codicon/i.test(rule.cssText || "")
							) {
								out.faceRules.push({
									cssText: String(rule.cssText).slice(
										0,
										300,
									),
									href: s.href || null,
								});
								const m =
									/url\(\s*["']?([^"')]+codicon\.ttf[^"')]*)["']?\s*\)/i.exec(
										rule.cssText || "",
									);
								if (m && !out.faceTTFURL) {
									try {
										out.faceTTFURL = new URL(
											m[1],
											location.href,
										).href;
									} catch (e) {
										/* ignore */
									}
								}
							}
						}
					} catch (e) {
						/* cross-origin stylesheet */
					}
				}
				for (const el of [
					...document.querySelectorAll(".codicon"),
				].slice(0, 80)) {
					const b = getComputedStyle(el, "::before");
					if (
						b &&
						b.content &&
						b.content !== "none" &&
						b.content !== "normal" &&
						b.content !== '""' &&
						b.content !== "''"
					) {
						out.glyph = {
							cls: String(el.className).slice(0, 120),
							content: b.content,
							fontFamily: b.fontFamily,
							fontSize: b.fontSize,
							fontWeight: b.fontWeight,
						};
						break;
					}
				}
				const perfTtf = out.perf.find((e) =>
					/codicon\.ttf(\?|$)/i.test(e.name),
				);
				const linkCSS = out.links.find((h) =>
					/codicon\.css(\?|$)/i.test(h),
				);
				out.ttfURL =
					(perfTtf && perfTtf.name) ||
					out.faceTTFURL ||
					(linkCSS
						? linkCSS.replace(
								/codicon\.css(\?.*)?$/i,
								"codicon.ttf",
							)
						: null) ||
					new URL(
						"/Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf",
						location.href,
					).href;
				out.cssURL =
					linkCSS ||
					out.ttfURL.replace(
						/codicon\.ttf(\?.*)?$/i,
						"codicon.css",
					);
				async function probe(url) {
					try {
						const res = await Promise.race([
							fetch(url, { cache: "no-store" }),
							new Promise((_, rej) =>
								setTimeout(
									() => rej(new Error("fetch timeout")),
									4000,
								),
							),
						]);
						return {
							bytes: (await res.arrayBuffer()).byteLength,
							contentType: res.headers.get("content-type"),
							ok: res.ok,
							status: res.status,
							url,
						};
					} catch (e) {
						return { error: String(e.message || e), url };
					}
				}
				out.ttfFetch = await probe(out.ttfURL);
				out.cssFetch = await probe(out.cssURL);
				return out;
			})
		: null;
	const perfTtf = page
		? (page.perf || []).find((e) => /codicon\.ttf/i.test(e.name))
		: null;
	const ttfVerifiedBy = [
		!!snapTtf &&
		((snapTtf.decoded_bytes || snapTtf.decodedBodySize || 0) > 0 ||
			(snapTtf.transfer_size || snapTtf.transferSize || 0) > 0 ||
			snapTtf.status === 200 ||
			snapTtf.ok === true)
			? "snapshot-assets"
			: null,
		!!perfTtf &&
		(perfTtf.responseStatus === 200 ||
			perfTtf.decodedBodySize > 0 ||
			perfTtf.transferSize > 0)
			? "performance-entry"
			: null,
		!!page?.ttfFetch &&
		page.ttfFetch.ok === true &&
		page.ttfFetch.status === 200 &&
		page.ttfFetch.bytes > 0
			? "direct-fetch"
			: null,
	].filter(Boolean);
	const glyphOk =
		!!page?.glyph &&
		/codicon/i.test(page.glyph.fontFamily || "") &&
		!!page.glyph.content &&
		page.glyph.content !== "none";
	const pass =
		i.source === "webview" &&
		i.font?.check === true &&
		faces.some((f) => f.status === "loaded") &&
		(i.dom?.codicon_elements || 0) > 0 &&
		(i.dom?.samples || []).some((s) =>
			/codicon/i.test(s.font_family || ""),
		) &&
		(!page || page.check === true) &&
		ttfVerifiedBy.length > 0 &&
		(!page || glyphOk);
	const cssOk =
		snapCSS.length > 0 ||
		(page &&
			((page.links || []).some((h) => /codicon\.css/i.test(h)) ||
				!!page.cssFetch?.ok));
	return {
		evidence: {
			codiconElements: i.dom?.codicon_elements,
			css: snapCSS,
			cssFetch: page?.cssFetch || null,
			cssOk,
			distinctClasses: i.dom?.distinct_classes,
			extensionIconsCount: (i.extension_icons || []).length,
			faceRules: page?.faceRules || [],
			font: i.font,
			glyph: page?.glyph || null,
			glyphOk,
			pageCheck: page
				? {
						check: page.check,
						codicons: page.codicons,
						loaded: page.loaded,
					}
				: null,
			performanceCodiconEntries: page?.perf || [],
			sample: (i.dom?.samples || []).slice(0, 2),
			snapshotAssets: snapAssets,
			source: i.source,
			stylesheetLinks: page?.links || [],
			ttf: page?.ttfFetch || perfTtf || snapTtf || null,
			ttfVerifiedBy,
		},
		pass,
	};
};
