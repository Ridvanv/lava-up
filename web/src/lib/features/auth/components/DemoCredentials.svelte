<script lang="ts">
	import CopyIcon from '@lucide/svelte/icons/copy';
	import KeyRoundIcon from '@lucide/svelte/icons/key-round';
	import WandSparklesIcon from '@lucide/svelte/icons/wand-sparkles';
	import { toast } from 'svelte-sonner';
	import { copyText } from '#lib/clipboard.js';
	import { Button } from '#lib/components/ui/button/index.js';

	type Props = {
		email: string;
		password: string;
		onFill: (email: string, password: string) => void;
	};
	let { email, password, onFill }: Props = $props();

	const rows = $derived([
		{ label: 'Email', value: email },
		{ label: 'Password', value: password }
	]);

	async function copy(label: string, value: string): Promise<void> {
		try {
			await copyText(value);
			toast.success(`${label} copied`);
		} catch {
			toast.error(`Could not copy the ${label.toLowerCase()}`);
		}
	}
</script>

<!-- Development only: rendered when PUBLIC_DEMO_LOGIN=true; shows the backend's dev seed account. -->
<section
	aria-labelledby="demo-credentials-title"
	class="rounded-xl border border-dashed border-lava/60 bg-lava/4 p-4"
>
	<div class="flex items-center justify-between">
		<h2
			id="demo-credentials-title"
			class="flex items-center gap-2 text-[12.5px] font-semibold tracking-wide text-lava2 uppercase"
		>
			<KeyRoundIcon class="size-3.5" /> Demo credentials
		</h2>
		<span class="rounded bg-hover px-1.5 py-0.5 text-[10.5px] font-medium text-ink2 uppercase">
			Dev login
		</span>
	</div>
	<dl class="mt-3 grid grid-cols-[88px_1fr] gap-y-1 font-mono text-[12.5px]">
		{#each rows as { label, value } (label)}
			<dt class="leading-6 text-ink3">{label}</dt>
			<dd class="flex min-w-0 items-center gap-1.5 font-medium text-ink">
				<span class="truncate">{value}</span>
				<Button
					variant="ghost"
					size="icon-xs"
					class="text-ink3"
					aria-label={`Copy ${label.toLowerCase()}`}
					onclick={() => copy(label, value)}
				>
					<CopyIcon />
				</Button>
			</dd>
		{/each}
	</dl>
	<Button
		variant="outline"
		size="sm"
		class="mt-3 h-7.5 bg-card2/40 px-3 text-[13px] font-normal"
		onclick={() => onFill(email, password)}
	>
		<WandSparklesIcon /> Fill demo credentials
	</Button>
	<p class="mt-3 text-[11.5px] leading-relaxed text-ink3">
		Development only: signs in to the seeded local account. Never shown in production.
	</p>
</section>
