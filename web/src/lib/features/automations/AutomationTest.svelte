<script lang="ts">
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import CircleXIcon from '@lucide/svelte/icons/circle-x';
	import FlaskConicalIcon from '@lucide/svelte/icons/flask-conical';
	import type { DryRunResponse, TaskResponse } from '@lavaup/sdk/rest';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import {
		describeAction,
		describeCondition,
		type AutomationLookup
	} from '#lib/features/tasks/automation-text.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';

	/** A dry run: what the rule would do for one ticket. Nothing is changed. */
	type Props = { automationId: string; spaceId: string; lookup: AutomationLookup };
	let { automationId, spaceId, lookup }: Props = $props();

	const api = getAppProvider().api;
	let key = $state('');
	let running = $state(false);
	let failure = $state<string | null>(null);
	let result = $state<{ task: TaskResponse; run: DryRunResponse } | null>(null);

	async function test(): Promise<void> {
		const wanted = key.trim().toUpperCase();

		if (wanted === '') return;
		running = true;
		failure = null;
		try {
			const task = await api.tasks.byKey(spaceId, wanted);

			result = { task, run: await api.automations.test(automationId, { task_id: task.id }) };
		} catch (error) {
			result = null;
			failure = describeApiError(error, `Could not test on ${wanted}.`);
		} finally {
			running = false;
		}
	}
</script>

<Card.Root class="bg-panel ring-line">
	<Card.Header>
		<Card.Title class="flex items-center gap-2 text-[14px]">
			<FlaskConicalIcon class="size-4 text-lava2" /> Test on a ticket
		</Card.Title>
		<Card.Description>
			See whether the rule would run for a ticket and what it would do. Nothing changes.
		</Card.Description>
	</Card.Header>
	<Card.Content class="flex flex-col gap-4">
		<form
			class="flex gap-2"
			onsubmit={(event: SubmitEvent) => {
				event.preventDefault();
				void test();
			}}
		>
			<Input
				bind:value={key}
				placeholder="Ticket key, e.g. WEB-12"
				class="h-8 max-w-56 font-mono text-[12.5px]"
				aria-label="Ticket key"
			/>
			<Button type="submit" size="sm" disabled={running || key.trim() === ''}>
				{#if running}<Spinner />{/if} Run test
			</Button>
		</form>

		{#if failure !== null}
			<Alert.Root variant="destructive">
				<Alert.Description>{failure}</Alert.Description>
			</Alert.Root>
		{/if}

		{#if result !== null}
			<div class="flex flex-col gap-3 text-[13px]">
				<p class={cn('font-medium', result.run.would_run ? 'text-ok' : 'text-ink2')}>
					{result.run.would_run
						? `It would run on ${result.task.key}.`
						: `It would not run on ${result.task.key}.`}
				</p>
				{#if result.run.conditions.length > 0}
					<ul class="flex flex-col gap-1">
						{#each result.run.conditions as item, index (index)}
							<li class="flex items-center gap-2">
								{#if item.passed}
									<CircleCheckIcon class="size-4 text-ok" />
								{:else}
									<CircleXIcon class="size-4 text-bad" />
								{/if}
								<span class={item.passed ? 'text-ink' : 'text-ink3'}>
									{describeCondition(item.condition, lookup)}
								</span>
							</li>
						{/each}
					</ul>
				{/if}
				{#if result.run.would_run}
					<div>
						<p class="mb-1 text-[12px] font-semibold tracking-wide text-ink3 uppercase">It would</p>
						<ul class="list-disc pl-5 text-ink2">
							{#each result.run.actions as action, index (index)}
								<li>{describeAction(action, lookup)}</li>
							{/each}
						</ul>
					</div>
				{:else if result.run.conditions.every((item) => item.passed)}
					<p class="text-[12.5px] text-ink3">
						Every condition holds: the rule is off, the ticket is archived, or it ran too often
						lately.
					</p>
				{/if}
			</div>
		{/if}
	</Card.Content>
</Card.Root>
