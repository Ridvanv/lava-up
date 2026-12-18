<script lang="ts">
	import { Input } from '#lib/components/ui/input/index.js';

	/** Inline rename of a sidebar item: Enter or leaving the field saves, Escape cancels. */
	type Props = {
		value: string;
		label: string;
		style?: string;
		onSave: (name: string) => void;
		onCancel: () => void;
	};
	let { value, label, style, onSave, onCancel }: Props = $props();

	// Starts as the current name and can be typed over (writable derived).
	let draft = $derived(value);
	let done = false;

	function finish(save: boolean): void {
		if (done) return;

		done = true;

		const name = draft.trim();

		if (save && name !== '' && name !== value) onSave(name);
		else onCancel();
	}
</script>

<div class="flex h-8 items-center pr-2" {style}>
	<Input
		bind:value={draft}
		autofocus
		maxlength={200}
		aria-label={label}
		class="h-7 border-lava bg-app px-2 text-[13px]"
		onkeydown={(event: KeyboardEvent) => {
			if (event.key === 'Enter') finish(true);
			if (event.key === 'Escape') finish(false);
		}}
		onblur={() => finish(true)}
	/>
</div>
