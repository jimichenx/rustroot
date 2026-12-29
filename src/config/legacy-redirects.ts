import type { SiteLocale } from './site';
import { GUIDE_PREFIX, listedPublicSlugs } from './course-slugs';

/** 旧正文路径的第一段。加 /guide/ 前缀后这些根路径腾出来给门户。 */
export const GUIDE_CONTENT_PREFIXES = [
	'memory',
	'types',
	'abstraction',
	'pointers',
	'concurrency',
	'architecture',
	'capstone',
	'epilogue',
	'appendix',
] as const;

/**
 * 不是「前面加 /guide/」就能对上的历史地址。
 * /ownership/ 是第一篇旧名；其余是中文站改过文件名的课。
 */
export function exactLegacyRedirects(locale: SiteLocale): Record<string, string> {
	const common: Record<string, string> = {
		'/about/author/': '/guide/about/author/',
		'/about/preface/': '/guide/about/preface/',
		'/ownership/': '/guide/memory/',
		'/ownership/rules/': '/guide/memory/ownership/',
		'/ownership/hard-triangle/': '/guide/memory/hard-triangle/',
		'/ownership/stack-and-heap/': '/guide/memory/stack-and-heap/',
		'/ownership/minimal-model/': '/guide/memory/minimal-model/',
		'/ownership/references/': '/guide/memory/references/',
		'/ownership/lifetimes/': '/guide/memory/lifetimes/',
		'/ownership/summary/': '/guide/memory/summary/',
	};
	if (locale !== 'zh') return common;
	return {
		...common,
		'/appendix/mechanisms/convention-traits/': '/guide/abstraction/ecosystem-traits/',
		'/appendix/comparisons/function-overloading/': '/guide/architecture/api-design-and-builder/',
		'/appendix/engineering/cargo-and-features/': '/guide/architecture/cargo-and-features/',
		'/architecture/builder-and-typestate/': '/guide/architecture/typestate-pattern/',
		'/guide/architecture/from-memory-to-types/': '/guide/epilogue/',
		'/architecture/from-memory-to-types/': '/guide/epilogue/',
	};
}

/** 当前正文的旧公开地址 → /guide/…。Astro 静态构建用它在旧路径上生成 HTML 跳转页。 */
export function contentMoveRedirects(contentDir: string): Record<string, string> {
	const map: Record<string, string> = {
		'/course/': `/${GUIDE_PREFIX}/`,
	};
	for (const slug of listedPublicSlugs(contentDir)) {
		if (slug === GUIDE_PREFIX) continue;
		if (!slug.startsWith(`${GUIDE_PREFIX}/`)) continue;
		const old = slug.slice(GUIDE_PREFIX.length + 1);
		map[`/${old}/`] = `/${slug}/`;
	}
	return map;
}

function withBarePath(path: string): string[] {
	if (path === '/') return [path];
	return path.endsWith('/') ? [path, path.slice(0, -1)] : [path, `${path}/`];
}

/** Cloudflare Pages `_redirects`。动态规则（通配）放在精确规则后面。 */
export function cloudflareRedirectsFile(locale: SiteLocale): string {
	const lines: string[] = [
		'# rustroot.dev 旧指南路径 → /guide/…。精确规则在前，通配在后。',
		'# 由构建写入 dist/en/_redirects，不要放进两边共用的 public/。',
	];
	for (const [from, to] of Object.entries(exactLegacyRedirects(locale))) {
		for (const source of withBarePath(from)) {
			lines.push(`${source} ${to} 301`);
		}
	}
	for (const source of withBarePath('/course/')) {
		lines.push(`${source} /${GUIDE_PREFIX}/ 301`);
	}
	for (const prefix of GUIDE_CONTENT_PREFIXES) {
		for (const source of withBarePath(`/${prefix}/`)) {
			lines.push(`${source} /${GUIDE_PREFIX}/${prefix}/ 301`);
		}
		lines.push(`/${prefix}/* /${GUIDE_PREFIX}/${prefix}/:splat 301`);
	}
	return `${lines.join('\n')}\n`;
}

