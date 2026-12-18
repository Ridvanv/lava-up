import prettier from 'eslint-config-prettier';
import path from 'node:path';
import js from '@eslint/js';
import svelte from 'eslint-plugin-svelte';
import { defineConfig, includeIgnoreFile } from 'eslint/config';
import globals from 'globals';
import ts from 'typescript-eslint';
import stylistic from '@stylistic/eslint-plugin';

const gitignorePath = path.resolve(import.meta.dirname, '.gitignore');

export default defineConfig(
	includeIgnoreFile(gitignorePath),
	js.configs.recommended,
	ts.configs.strictTypeChecked,
	svelte.configs.recommended,
	prettier,
	svelte.configs.prettier,
	{
		languageOptions: {
			parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
			globals: { ...globals.browser, ...globals.node }
		},
		rules: {
			// typescript-eslint strongly recommend that you do not use the no-undef lint rule on TypeScript projects.
			// see: https://typescript-eslint.io/troubleshooting/faqs/eslint/#i-get-errors-from-the-no-undef-rule-about-global-variables-not-being-defined-even-though-there-are-no-typescript-errors
			'no-undef': 'off'
		}
	},
	{
		files: ['**/*.svelte', '**/*.svelte.ts', '**/*.svelte.js'],
		languageOptions: {
			parserOptions: {
				projectService: true,
				tsconfigRootDir: import.meta.dirname,
				extraFileExtensions: ['.svelte'],
				parser: ts.parser
			}
		}
	},
	{
		// Override or add rule settings here, such as:
		// 'svelte/button-has-type': 'error'
		plugins: { '@stylistic': stylistic },
		rules: {
			// Configured once instead of inline disables: `to` targets are validated with
			// safeRedirectTarget() before goto(), and internal hrefs are built with resolve()/viewHref().
			'svelte/no-navigation-without-resolve': ['error', { ignoreGoto: true, ignoreLinks: true }],
			// Type-strict frontend (owner direction 2026-11-28): no any, no casts, no non-null
			// assertions, no runtime function sniffing. Validate unknown data with Zod instead.
			'@typescript-eslint/no-explicit-any': 'error',
			// `onclick={() => (open = true)}` event-handler shorthands are fine.
			'@typescript-eslint/no-confusing-void-expression': ['error', { ignoreArrowShorthand: true }],
			'@typescript-eslint/consistent-type-assertions': ['error', { assertionStyle: 'never' }],
			'@typescript-eslint/no-non-null-assertion': 'error',
			'@typescript-eslint/restrict-template-expressions': ['error', { allowNumber: true }],
			// Buttons are always the shadcn Button (owner direction); only components/ui may use <button>.
			'svelte/no-restricted-html-elements': [
				'error',
				{
					elements: ['button'],
					message: 'Use Button from #lib/components/ui/button instead of a raw <button>.'
				}
			],
			// Readable code (owner direction): descriptive names, no single letters (`_` = unused).
			'id-length': ['error', { min: 2, exceptions: ['_'], properties: 'never' }],
			// Breathing room: blank line before return, after declarations, around functions/classes.
			'@stylistic/padding-line-between-statements': [
				'error',
				{ blankLine: 'always', prev: '*', next: 'return' },
				{ blankLine: 'always', prev: ['const', 'let'], next: '*' },
				{ blankLine: 'any', prev: ['const', 'let'], next: ['const', 'let'] },
				{ blankLine: 'always', prev: '*', next: ['function', 'class', 'export'] },
				{ blankLine: 'always', prev: ['function', 'class'], next: '*' }
			],
			'no-restricted-syntax': [
				'error',
				{
					selector:
						"BinaryExpression:has(UnaryExpression[operator='typeof']):has(Literal[value='function'])",
					message: "No typeof x === 'function': give values precise types (or validate with Zod)."
				}
			]
		}
	},
	{
		// shadcn-svelte generated components (owned, restyled): their untyped bits-ui props trip the
		// type-aware rules, which are checked by svelte-check instead.
		files: ['src/lib/components/ui/**'],
		rules: {
			'svelte/no-restricted-html-elements': 'off',
			'svelte/no-navigation-without-resolve': 'off'
		}
	}
);
