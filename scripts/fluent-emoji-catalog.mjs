#!/usr/bin/env node
// Builds backend/assets/fluent-emoji.json from Microsoft's Fluent Emoji repository
// (https://github.com/microsoft/fluentui-emoji, MIT licensed), pinned to one commit.
//
// Each entry: the emoji's id (its unicode code points, dash-joined), glyph, name,
// group, keywords, a :shortcode: and the 3D image path inside the repository. The
// backend embeds this file and serves the images, caching them on first use.
//
//   node scripts/fluent-emoji-catalog.mjs [commit]

import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO = 'microsoft/fluentui-emoji';
const COMMIT = process.argv[2] ?? '1ffb34c752ecf5d402f04cfb4b392c77f57c54bc';
const OUT = join(dirname(fileURLToPath(import.meta.url)), '..', 'backend', 'assets', 'fluent-emoji.json');
const GROUPS = [
	'Smileys & Emotion',
	'People & Body',
	'Animals & Nature',
	'Food & Drink',
	'Travel & Places',
	'Activities',
	'Objects',
	'Symbols',
	'Flags'
];

async function json(url) {
	for (let attempt = 1; ; attempt += 1) {
		const response = await fetch(url, { headers: { 'user-agent': 'fluent-emoji-catalog' } });

		if (response.ok) return response.json();
		if (attempt >= 4) throw new Error(`${response.status} ${url}`);
		await new Promise((done) => setTimeout(done, attempt * 500));
	}
}

async function pool(items, size, work) {
	const out = new Array(items.length);
	let next = 0;

	await Promise.all(
		Array.from({ length: size }, async () => {
			while (next < items.length) {
				const index = next++;

				out[index] = await work(items[index]);
			}
		})
	);

	return out;
}

const tree = await json(`https://api.github.com/repos/${REPO}/git/trees/${COMMIT}?recursive=1`);

if (tree.truncated) throw new Error('The repository tree came back truncated.');
const files = tree.tree.filter((entry) => entry.type === 'blob').map((entry) => entry.path);
const folders = files
	.filter((path) => /^assets\/[^/]+\/metadata\.json$/.test(path))
	.map((path) => path.slice('assets/'.length, -'/metadata.json'.length));
const images = new Map();

for (const path of files) {
	const match = /^assets\/([^/]+)\/(?:Default\/)?3D\/[^/]+\.png$/.exec(path);

	if (match !== null) images.set(match[1], path.slice('assets/'.length));
}

const raw = (path) =>
	`https://raw.githubusercontent.com/${REPO}/${COMMIT}/assets/${path.split('/').map(encodeURIComponent).join('/')}`;
// Unicode's own ordering (emoji-test.txt), so the picker starts with 😀 rather than A–Z.
const unicodeOrder = new Map();
const plain = (codes) => codes.toLowerCase().split(/[\s-]+/).filter((code) => code !== 'fe0f').join('-');
const testFile = await fetch('https://unicode.org/Public/emoji/latest/emoji-test.txt').then((response) =>
	response.ok ? response.text() : ''
);

for (const line of testFile.split('\n')) {
	const match = /^([0-9A-F ]+?)\s*;\s*fully-qualified/.exec(line);

	if (match !== null && !unicodeOrder.has(plain(match[1]))) unicodeOrder.set(plain(match[1]), unicodeOrder.size);
}

const metas = await pool(folders, 24, async (folder) => [folder, await json(raw(`${folder}/metadata.json`))]);
const seen = new Set();
const shortcodes = new Set();
const emojis = [];

for (const [folder, meta] of metas) {
	const image = images.get(folder);

	if (image === undefined || typeof meta.glyph !== 'string' || typeof meta.unicode !== 'string') continue;
	const id = meta.unicode.trim().toLowerCase().split(/\s+/).join('-');

	if (seen.has(id)) continue;
	seen.add(id);
	let shortcode = (meta.cldr ?? folder)
		.toLowerCase()
		.normalize('NFKD')
		.replace(/[̀-ͯ]/g, '')
		.replace(/[^a-z0-9+-]+/g, '_')
		.replace(/^_+|_+$/g, '');

	while (shortcodes.has(shortcode)) shortcode = `${shortcode}_`;
	shortcodes.add(shortcode);
	emojis.push({
		id,
		glyph: meta.glyph,
		name: folder,
		shortcode,
		group: GROUPS.includes(meta.group) ? meta.group : 'Symbols',
		keywords: [...new Set((meta.keywords ?? []).map((word) => String(word).toLowerCase()))].slice(0, 12),
		image,
		order: unicodeOrder.get(plain(id)) ?? Number.MAX_SAFE_INTEGER
	});
}

emojis.sort(
	(left, right) =>
		GROUPS.indexOf(left.group) - GROUPS.indexOf(right.group) ||
		left.order - right.order ||
		left.name.localeCompare(right.name)
);
const catalog = {
	source: `https://github.com/${REPO}`,
	commit: COMMIT,
	license: 'MIT',
	groups: GROUPS,
	emojis: emojis.map(({ order: _order, ...emoji }) => emoji)
};

writeFileSync(OUT, `${JSON.stringify(catalog)}\n`);
console.log(`Wrote ${catalog.emojis.length} emojis to ${OUT}`);
