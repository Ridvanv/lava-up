<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';

	// Archiving is the only removal the API offers for spaces and lists: it hides them and can be undone.
	type Props = {
		open: boolean;
		kind: 'space' | 'folder' | 'list';
		name: string;
		onArchive: () => Promise<unknown>;
	};
	let { open = $bindable(false), kind, name, onArchive }: Props = $props();

	let busy = $state(false);

	async function archive(): Promise<void> {
		busy = true;
		try {
			await onArchive();
			open = false;
		} catch (problem) {
			toast.error(describeApiError(problem, `Could not archive the ${kind}.`));
		} finally {
			busy = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="border-line sm:max-w-105">
		<Dialog.Header>
			<Dialog.Title>Archive {name}?</Dialog.Title>
			<Dialog.Description>
				This hides the {kind} from the sidebar. It can be restored later.
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button variant="ghost" onclick={() => (open = false)}>Cancel</Button>
			<Button disabled={busy} onclick={() => void archive()}>Archive {kind}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
