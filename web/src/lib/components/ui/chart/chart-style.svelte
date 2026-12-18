<script lang="ts">
	import { THEME_NAMES, THEMES, type ChartConfig } from './chart-utils.js';

	let { id, config }: { id: string; config: ChartConfig } = $props();

	const colorConfig = $derived(
		Object.entries(config).filter(
			([, item]) => item.theme !== undefined || item.color !== undefined
		)
	);

	const themeContents = $derived.by(() => {
		if (colorConfig.length === 0) return;

		const themeContents = [];

		for (const theme of THEME_NAMES) {
			const prefix = THEMES[theme];
			let content = `${prefix} [data-chart=${id}] {\n`;
			const color = colorConfig.map(([key, itemConfig]) => {
				const color = itemConfig.theme?.[theme] ?? itemConfig.color;

				return color ? `\t--color-${key}: ${color};` : null;
			});

			content += color.join('\n') + '\n}';

			themeContents.push(content);
		}

		return themeContents.join('\n');
	});
</script>

{#if themeContents}
	{#key id}
		<svelte:element this={'style'}>
			{themeContents}
		</svelte:element>
	{/key}
{/if}
