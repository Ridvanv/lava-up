<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import XIcon from '@lucide/svelte/icons/x';
	import { refreshAll } from '$app/navigation';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';

	// Inline "New …" in the sidebar: Enter or the check button saves, Esc or ✕ closes. Errors stay in the row.
	type Props = {
		label: string;
		style: string;
		validate: (name: string) => string | null;
		onCreate: (name: string) => Promise<unknown>;
		failure: string;
		onClose: () => void;
	};
	let { label, style, validate, onCreate, failure, onClose }: Props = $props();

	let name = $state('');
	let error = $state<string | null>(null);
	let saving = $state(false);

	async function save(): Promise<void> {
		const value = name.trim();

		if (value === '' || saving) return;
		error = validate(value);
		if (error !== null) return;

		saving = true;
		try {
			await onCreate(value);
			await refreshAll(); // the sidebar tree shows the new item
			onClose();
		} catch (problem) {
			error = describeApiError(problem, failure);
		} finally {
			saving = false;
		}
	}
</script>

<div class="pr-2" {style}>
	<form
		class="flex h-8 items-center gap-1"
		onsubmit={(event) => {
			event.preventDefault();
			void save();
		}}
	>
		<Input
			bind:value={name}
			autofocus
			placeholder={label}
			aria-label={label}
			aria-invalid={error !== null}
			aria-describedby={error === null ? undefined : 'sidebar-create-error'}
			class="h-7 min-w-0 flex-1 border-lava bg-app px-2 text-[13px]"
			onkeydown={(event: KeyboardEvent) => {
				if (event.key === 'Escape') onClose();
			}}
		/>
		<Button
			type="submit"
			variant="ghost"
			size="icon-xs"
			class="text-ink2 hover:bg-line hover:text-ink"
			aria-label="Save"
			title="Save (Enter)"
			disabled={saving || name.trim() === ''}
		>
			<CheckIcon />
		</Button>
		<Button
			variant="ghost"
			size="icon-xs"
			class="text-ink2 hover:bg-line hover:text-ink"
			aria-label="Close"
			onclick={onClose}
		>
			<XIcon />
		</Button>
	</form>
	{#if error !== null}
		<p id="sidebar-create-error" class="pl-1 text-[12px] text-bad" role="alert">{error}</p>
	{/if}
</div>
