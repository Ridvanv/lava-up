<script lang="ts">
	import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
	import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SquareIcon from '@lucide/svelte/icons/square';
	import XIcon from '@lucide/svelte/icons/x';
	import type { TemplateResponse } from '@lavaup/sdk/rest';
	import { tick } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Separator } from '#lib/components/ui/separator/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import {
		cleanItems,
		draftItem,
		insertAfter,
		itemsOf,
		moveItem,
		type DraftItem
	} from './templates';

	/**
	 * Builds or edits a to-do list template (ClickUp's "Save as template" / Template Center
	 * builder): details on the left, the items as editable rows, and a live preview.
	 */
	type Props = {
		open: boolean;
		spaces: readonly { id: string; name: string }[];
		/** Edit this template; null creates one. */
		template: TemplateResponse | null;
		/** Copy this template's content into a new one ("Duplicate"). */
		copyOf?: TemplateResponse | null;
		defaultSpaceId: string;
		onSaved: () => Promise<void>;
	};
	let {
		open = $bindable(),
		spaces,
		template,
		copyOf = null,
		defaultSpaceId,
		onSaved
	}: Props = $props();

	const api = getAppProvider().api;
	const MAX_NAME = 100;
	let name = $state('');
	let description = $state('');
	let spaceId = $state('');
	let items = $state<DraftItem[]>([]);
	let saving = $state(false);
	let attempted = $state(false);
	let inputs = $state<Record<string, HTMLInputElement | null>>({});

	const source = $derived(template ?? copyOf);
	const editing = $derived(template !== null);
	const saved = $derived(cleanItems(items));
	const nameError = $derived(
		name.trim() === ''
			? 'Give the template a name.'
			: name.trim().length > MAX_NAME
				? 'At most 100 characters.'
				: null
	);
	const spaceName = $derived(spaces.find((space) => space.id === spaceId)?.name ?? 'Pick a space');

	// Each time the dialog opens it starts from the template (or a blank one).
	$effect(() => {
		if (!open) return;
		name =
			source === null
				? ''
				: copyOf !== null && template === null
					? `${source.name} (copy)`
					: source.name;
		description = source?.description ?? '';
		spaceId = source?.workspace_id ?? defaultSpaceId;
		const texts = source === null ? [] : itemsOf(source.payload);

		items = texts.length === 0 ? [draftItem(), draftItem()] : texts.map((text) => draftItem(text));
		attempted = false;
	});

	async function focusRow(id: string | undefined): Promise<void> {
		await tick();
		if (id !== undefined) inputs[id]?.focus();
	}

	function onRowKey(event: KeyboardEvent, index: number): void {
		const row = items[index];

		if (row === undefined) return;
		if (event.key === 'Enter') {
			event.preventDefault();
			items = insertAfter(items, index);
			void focusRow(items[index + 1]?.id);
		} else if (event.key === 'Backspace' && row.text === '' && items.length > 1) {
			event.preventDefault();
			items = items.filter((item) => item.id !== row.id);
			void focusRow(items[Math.max(0, index - 1)]?.id);
		} else if (event.key === 'ArrowUp' && event.altKey) {
			event.preventDefault();
			items = moveItem(items, index, -1);
			void focusRow(row.id);
		} else if (event.key === 'ArrowDown' && event.altKey) {
			event.preventDefault();
			items = moveItem(items, index, 1);
			void focusRow(row.id);
		}
	}

	function addRow(): void {
		items = [...items, draftItem()];
		void focusRow(items.at(-1)?.id);
	}

	async function save(): Promise<void> {
		attempted = true;
		if (nameError !== null || spaceId === '') return;
		saving = true;
		try {
			const body = {
				name: name.trim(),
				description: description.trim() === '' ? null : description.trim(),
				payload: { items: saved.map((text) => ({ text })) }
			};

			if (template === null) await api.templates.create(spaceId, { kind: 'todo_list', ...body });
			else await api.templates.update(template.id, body);
			toast.success(template === null ? `Template “${body.name}” created` : 'Template saved');
			open = false;
			await onSaved();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save the template.'));
		} finally {
			saving = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="gap-0 p-0 sm:max-w-[920px]">
		<Dialog.Header class="border-b border-line2 px-6 py-4">
			<Dialog.Title class="flex items-center gap-2">
				<span class="flex size-7 items-center justify-center rounded-md bg-lava/15 text-lava2">
					<ListTodoIcon class="size-4" />
				</span>
				{editing ? 'Edit template' : 'New to-do list template'}
			</Dialog.Title>
			<Dialog.Description>
				Lists started from this template get these items, unchecked, in this order.
			</Dialog.Description>
		</Dialog.Header>

		<form
			class="grid max-h-[70vh] min-h-0 md:grid-cols-[minmax(0,1fr)_300px]"
			onsubmit={(event: SubmitEvent) => {
				event.preventDefault();
				void save();
			}}
		>
			<div class="flex min-h-0 flex-col gap-5 overflow-y-auto px-6 py-5">
				<div class="grid gap-4 sm:grid-cols-[minmax(0,1fr)_200px]">
					<div class="flex flex-col gap-1.5">
						<Label for="template-name">Template name</Label>
						<Input
							id="template-name"
							bind:value={name}
							placeholder="e.g. Release checklist"
							maxlength={MAX_NAME}
							aria-invalid={attempted && nameError !== null}
						/>
						{#if attempted && nameError !== null}
							<p class="text-[12px] text-red-600 dark:text-red-400">{nameError}</p>
						{/if}
					</div>
					<div class="flex flex-col gap-1.5">
						<Label for="template-space">Space</Label>
						<Select.Root type="single" bind:value={spaceId} disabled={editing}>
							<Select.Trigger id="template-space" class="h-9 w-full">{spaceName}</Select.Trigger>
							<Select.Content>
								{#each spaces as space (space.id)}
									<Select.Item value={space.id} label={space.name}>{space.name}</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
				</div>
				<div class="flex flex-col gap-1.5">
					<Label for="template-description">
						Description <span class="font-normal text-ink3">(optional)</span>
					</Label>
					<Textarea
						id="template-description"
						bind:value={description}
						rows={2}
						maxlength={500}
						placeholder="When to use it, and who it is for."
					/>
				</div>

				<Separator />

				<div class="flex flex-col gap-2">
					<div class="flex items-baseline justify-between">
						<Label>Items</Label>
						<span class="text-[11.5px] text-ink3">
							Enter adds a row · Alt+↑/↓ moves · Backspace on an empty row removes it
						</span>
					</div>
					<ol class="flex flex-col gap-1">
						{#each items as item, index (item.id)}
							<li class="group/row flex items-center gap-1.5">
								<span class="w-5 text-right text-[11.5px] text-ink3 tnum">{index + 1}</span>
								<SquareIcon class="size-3.5 shrink-0 text-ink3" />
								<Input
									bind:ref={
										() => inputs[item.id] ?? null,
										(element: HTMLInputElement | null) => (inputs[item.id] = element)
									}
									bind:value={item.text}
									onkeydown={(event: KeyboardEvent) => onRowKey(event, index)}
									placeholder={index === 0 ? 'First thing to do' : 'Next item'}
									maxlength={500}
									class="h-8 border-transparent bg-transparent text-[13px] shadow-none hover:border-line focus-visible:border-line dark:bg-transparent"
									aria-label={`Item ${String(index + 1)}`}
								/>
								<div
									class="flex opacity-0 group-focus-within/row:opacity-100 group-hover/row:opacity-100"
								>
									<Button
										variant="ghost"
										size="icon-xs"
										aria-label="Move up"
										disabled={index === 0}
										onclick={() => (items = moveItem(items, index, -1))}
									>
										<ArrowUpIcon />
									</Button>
									<Button
										variant="ghost"
										size="icon-xs"
										aria-label="Move down"
										disabled={index === items.length - 1}
										onclick={() => (items = moveItem(items, index, 1))}
									>
										<ArrowDownIcon />
									</Button>
									<Button
										variant="ghost"
										size="icon-xs"
										aria-label="Remove item"
										onclick={() => (items = items.filter((row) => row.id !== item.id))}
									>
										<XIcon />
									</Button>
								</div>
							</li>
						{/each}
					</ol>
					<Button
						variant="ghost"
						size="sm"
						class="self-start text-ink2"
						disabled={items.length >= 200}
						onclick={addRow}
					>
						<PlusIcon /> Add item
					</Button>
				</div>
			</div>

			<aside
				class="flex min-h-0 flex-col gap-3 overflow-y-auto border-t border-line2 bg-card2/50 px-5 py-5 md:border-t-0 md:border-l"
				aria-label="Preview"
			>
				<p class="text-[11px] font-semibold tracking-wide text-ink3 uppercase">Preview</p>
				<div class="flex flex-col gap-2 rounded-lg border border-line2 bg-card p-3">
					<div class="flex items-center gap-2">
						<ListTodoIcon class="size-4 text-lava2" />
						<span class="truncate text-[13px] font-semibold text-ink">
							{name.trim() === '' ? 'Untitled template' : name.trim()}
						</span>
						<span class="ml-auto text-[11.5px] text-ink3 tnum">0/{saved.length}</span>
					</div>
					{#if description.trim() !== ''}
						<p class="text-[12px] text-ink3">{description.trim()}</p>
					{/if}
					{#if saved.length === 0}
						<p class="py-3 text-center text-[12px] text-ink3">Items you add appear here.</p>
					{:else}
						<ul class="flex flex-col gap-1">
							{#each saved as text, index (index)}
								<li class="flex items-center gap-2 text-[12.5px] text-ink2">
									<SquareIcon class="size-3.5 shrink-0 text-ink3" />
									<span class="truncate">{text}</span>
								</li>
							{/each}
						</ul>
					{/if}
				</div>
				<p class="text-[11.5px] text-ink3">
					In {spaceName}. Anyone in the space can start a list from it on My Work.
				</p>
			</aside>

			<Dialog.Footer class="m-0 items-center rounded-b-xl px-6 py-3 sm:flex-row md:col-span-2">
				<span class="mr-auto self-center text-[12px] text-ink3">
					{saved.length} item{saved.length === 1 ? '' : 's'}
				</span>
				<Button variant="ghost" type="button" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" disabled={saving}>
					{#if saving}<Spinner />{/if}
					{editing ? 'Save changes' : 'Create template'}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
