<script lang="ts">
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import type { ListNode } from '../space-tree';

	// "+ Task" in the backlog with several lists: pick the list the new task goes into.
	type Props = { open: boolean; lists: readonly ListNode[]; onChoose: (listId: string) => void };
	let { open = $bindable(false), lists, onChoose }: Props = $props();

	function choose(listId: string): void {
		open = false;
		onChoose(listId);
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="border-line sm:max-w-[420px]">
		<Dialog.Header>
			<Dialog.Title>Add task to…</Dialog.Title>
			<Dialog.Description>Pick the list the new task goes into.</Dialog.Description>
		</Dialog.Header>
		<div class="grid gap-1">
			{#each lists as list (list.id)}
				<Button
					variant="ghost"
					class="h-9 justify-start gap-2 px-2.5 font-normal text-ink"
					onclick={() => choose(list.id)}
				>
					<ListTodoIcon class="size-4 text-ink2" />
					{list.name}
				</Button>
			{/each}
		</div>
	</Dialog.Content>
</Dialog.Root>
