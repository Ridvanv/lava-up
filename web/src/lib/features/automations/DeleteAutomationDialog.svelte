<script lang="ts">
	import type { AutomationResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';

	// "Delete automation?" — deleting also drops its run history, so it asks first.
	type Props = {
		automation: AutomationResponse | null;
		busy?: boolean;
		onConfirm: (automation: AutomationResponse) => void;
		onCancel: () => void;
	};
	let { automation, busy = false, onConfirm, onCancel }: Props = $props();
</script>

<Dialog.Root
	open={automation !== null}
	onOpenChange={(open: boolean) => {
		if (!open) onCancel();
	}}
>
	<Dialog.Content class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>Delete automation?</Dialog.Title>
			<Dialog.Description>
				“{automation?.name}” stops running and its run history is removed. Turn it off instead if
				you may need it again.
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button variant="ghost" onclick={onCancel}>Cancel</Button>
			<Button
				variant="destructive"
				disabled={busy}
				onclick={() => {
					if (automation !== null) onConfirm(automation);
				}}
			>
				Delete automation
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
