import { getContext, setContext, type Component, type Snippet } from 'svelte';
import type { Tooltip } from 'layerchart';
import { z } from 'zod';

export const THEMES = { light: '', dark: '.dark' } as const;

export const THEME_NAMES = ['light', 'dark'] as const;

export type ChartConfig = {
	[k in string]: {
		label?: string;
		icon?: Component;
	} & (
		| { color?: string; theme?: never }
		| { color?: never; theme: Record<keyof typeof THEMES, string> }
	);
};

export type ExtractSnippetParams<T> = T extends Snippet<[infer P]> ? P : never;

export type TooltipPayload = Tooltip.TooltipSeries;

/** An unknown value read as a plain record (tooltip payloads and chart rows are untyped). */
const looseRecord = z.record(z.string(), z.unknown());

function stringProp(source: unknown, key: string): string | undefined {
	const parsed = looseRecord.safeParse(source);

	if (!parsed.success) return undefined;
	const value = z.string().safeParse(parsed.data[key]);

	return value.success ? value.data : undefined;
}

/** The chart config entry for a tooltip item: by key, label, a string field of the item, its config or the row. */
export function getPayloadConfigFromPayload(
	config: ChartConfig,
	payload: TooltipPayload | undefined,
	key: string,
	data: unknown
): ChartConfig[string] | undefined {
	if (payload === undefined) return undefined;
	const configLabelKey =
		payload.key === key || payload.label === key
			? key
			: (stringProp(payload, key) ??
				stringProp(looseRecord.safeParse(payload).data?.['config'], key) ??
				stringProp(data, key) ??
				key);

	return config[configLabelKey] ?? config[key];
}

type ChartContextValue = {
	config: ChartConfig;
};

const chartContextKey = Symbol('chart-context');

export function setChartContext(value: ChartContextValue) {
	return setContext(chartContextKey, value);
}

export function useChart() {
	return getContext<ChartContextValue>(chartContextKey);
}
