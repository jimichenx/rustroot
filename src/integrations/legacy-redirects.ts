import { writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { AstroIntegration } from 'astro';
import { cloudflareRedirectsFile } from '../config/legacy-redirects';
import { SITE_LOCALE } from '../config/site';

/** 英文站构建结束时写入 dist/en/_redirects，给 Cloudflare Pages 做 HTTP 301。 */
export function legacyRedirects(): AstroIntegration {
	return {
		name: 'rustroot-legacy-redirects',
		hooks: {
			'astro:build:done': async ({ dir }) => {
				if (SITE_LOCALE !== 'en') return;
				const root = fileURLToPath(dir);
				await writeFile(path.join(root, '_redirects'), cloudflareRedirectsFile('en'));
			},
		},
	};
}
