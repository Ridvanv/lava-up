<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import CopyPlusIcon from '@lucide/svelte/icons/copy-plus';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import XIcon from '@lucide/svelte/icons/x';
	import type { TemplateResponse, TodoItemResponse, TodoListResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';

	type Todo = {
		spaceId: string;
		spaceName: string;
		list: TodoListResponse;
		items: TodoItemResponse[];
	};
	type Props = {
		todos: readonly Todo[];
		templates: readonly TemplateResponse[];
		spaces: readonly { id: string; name: string }[];
		onChanged: () => Promise<void>;
	};
	let { todos, templates, spaces, onChanged }: Props = $props();

	const api = getAppProvider().api;
	let lists = $state<Todo[]>(untrack(() => todos.map((todo) => ({ ...todo }))));
	let drafts = $state<Record<string, string>>({});
	let creating = $state(false);
	let newName = $state('');
	let newSpace = $state(untrack(() => spaces[0]?.id ?? ''));
	let newTemplate = $state('blank');
	const spaceTemplates = $derived(
		templates.filter((template) => template.workspace_id === newSpace)
	);

	$effect(() => {
		const next = todos;

		untrack(() => (lists = next.map((todo) => ({ ...todo }))));
	});

	function patchItem(listId: string, item: TodoItemResponse | null, removeId?: string): void {
		lists = lists.map((todo) =>
			todo.list.id !== listId
				? todo
				: {
						...todo,
						items:
							removeId !== undefined
								? todo.items.filter((entry) => entry.id !== removeId)
								: item === null
									? todo.items
									: todo.items.some((entry) => entry.id === item.id)
										? todo.items.map((entry) => (entry.id === item.id ? item : entry))
										: [...todo.items, item]
					}
		);
	}

	async function toggle(listId: string, item: TodoItemResponse, done: boolean): Promise<void> {
		patchItem(listId, { ...item, done });
		try {
			patchItem(listId, await api.todoLists.updateItem(item.id, { done }));
		} catch (error) {
			patchItem(listId, item);
			toast.error(describeApiError(error, 'Could not update the item.'));
		}
	}

	async function add(listId: string): Promise<void> {
		const text = (drafts[listId] ?? '').trim();

		if (text === '') return;
		drafts = { ...drafts, [listId]: '' };
		try {
			patchItem(listId, await api.todoLists.createItem(listId, { text }));
		} catch (error) {
			drafts = { ...drafts, [listId]: text };
			toast.error(describeApiError(error, 'Could not add the item.'));
		}
	}

	async function remove(listId: string, item: TodoItemResponse): Promise<void> {
		patchItem(listId, null, item.id);
		try {
			await api.todoLists.deleteItem(item.id);
		} catch (error) {
			patchItem(listId, item);
			toast.error(describeApiError(error, 'Could not delete the item.'));
		}
	}

	async function archive(todo: Todo): Promise<void> {
		try {
			await api.todoLists.archive(todo.list.id);
			toast.success(`${todo.list.name} archived`);
			await onChanged();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not archive the list.'));
		}
	}

	async function createList(): Promise<void> {
		const name = newName.trim();

		const template = spaceTemplates.find((item) => item.id === newTemplate);

		if ((name === '' && template === undefined) || newSpace === '') return;
		try {
			if (template === undefined) await api.todoLists.create(newSpace, { name });
			else await api.templates.instantiate(template.id, { title: name === '' ? null : name });
			[newName, newTemplate, creating] = ['', 'blank', false];
			toast.success(`${name === '' ? (template?.name ?? 'List') : name} created`);
			await onChanged();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not create the list.'));
		}
	}

	async function saveAsTemplate(todo: Todo): Promise<void> {
		try {
			await api.templates.create(todo.spaceId, {
				kind: 'todo_list',
				name: todo.list.name,
				description: todo.list.description,
				payload: {
					items: todo.items
						.toSorted((left, right) => left.position - right.position)
						.map((item) => ({ text: item.text }))
				}
			});
			toast.success(`Saved ${todo.list.name} as a template`);
			await onChanged();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save the template.'));
		}
	}
</script>

<Card.Root class="border-line bg-card2/60">
	<Card.Header>
		<Card.Title class="text-[14px]">To-do lists</Card.Title>
		<Card.Description>Quick checklists for each space, outside the task flow.</Card.Description>
		<Card.Action>
			<Button variant="outline" size="sm" onclick={() => (creating = !creating)}>
				<PlusIcon /> New list
			</Button>
		</Card.Action>
	</Card.Header>
	<Card.Content class="flex flex-col gap-4">
		{#if creating}
			<form
				class="flex flex-wrap items-center gap-2"
				onsubmit={(event: SubmitEvent) => {
					event.preventDefault();
					void createList();
				}}
			>
				<Input
					bind:value={newName}
					placeholder={newTemplate === 'blank' ? 'List name' : 'Name (optional)'}
					class="h-8 max-w-60"
					maxlength={100}
				/>
				<Select.Root type="single" bind:value={newSpace}>
					<Select.Trigger class="h-8 w-48">
						{spaces.find((space) => space.id === newSpace)?.name ?? 'Space'}
					</Select.Trigger>
					<Select.Content>
						{#each spaces as space (space.id)}
							<Select.Item value={space.id} label={space.name}>{space.name}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
				{#if spaceTemplates.length > 0}
					<Select.Root type="single" bind:value={newTemplate}>
						<Select.Trigger class="h-8 w-48">
							{spaceTemplates.find((item) => item.id === newTemplate)?.name ?? 'Blank list'}
						</Select.Trigger>
						<Select.Content>
							<Select.Item value="blank" label="Blank list">Blank list</Select.Item>
							{#each spaceTemplates as template (template.id)}
								<Select.Item value={template.id} label={template.name}>
									{template.name}
								</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
				{/if}
				<Button type="submit" size="sm" disabled={newName.trim() === '' && newTemplate === 'blank'}>
					Create
				</Button>
			</form>
		{/if}

		{#if lists.length === 0}
			<p class="py-4 text-center text-[13px] text-ink3">
				No to-do lists yet. Create one for things that are not tasks.
			</p>
		{:else}
			<div class="grid gap-3 md:grid-cols-2">
				{#each lists as todo (todo.list.id)}
					{@const done = todo.items.filter((item) => item.done).length}
					<section class="flex flex-col gap-2 rounded-lg border border-line2 bg-card p-3">
						<header class="flex items-center gap-2">
							<ListTodoIcon class="size-4 text-lava2" />
							<h3 class="truncate text-[13px] font-semibold text-ink">{todo.list.name}</h3>
							<span class="truncate text-[11.5px] text-ink3">{todo.spaceName}</span>
							<span class="ml-auto text-[11.5px] text-ink3 tnum">
								{done}/{todo.items.length}
							</span>
							<Button
								variant="ghost"
								size="icon-xs"
								aria-label={`Save ${todo.list.name} as a template`}
								title="Save as template"
								onclick={() => void saveAsTemplate(todo)}
							>
								<CopyPlusIcon />
							</Button>
							<Button
								variant="ghost"
								size="icon-xs"
								aria-label={`Archive ${todo.list.name}`}
								onclick={() => void archive(todo)}
							>
								<ArchiveIcon />
							</Button>
						</header>
						<ul class="flex flex-col">
							{#each todo.items.toSorted((left, right) => left.position - right.position) as item (item.id)}
								<li class="group/todo flex min-h-7 items-center gap-2 text-[13px]">
									<Checkbox
										checked={item.done}
										onCheckedChange={(next: boolean) => void toggle(todo.list.id, item, next)}
										aria-label={item.text}
									/>
									<span class={cn('flex-1 truncate', item.done && 'text-ink3 line-through')}>
										{item.text}
									</span>
									<Button
										variant="ghost"
										size="icon-xs"
										class="opacity-0 group-hover/todo:opacity-100 focus-visible:opacity-100"
										aria-label={`Delete ${item.text}`}
										onclick={() => void remove(todo.list.id, item)}
									>
										<XIcon />
									</Button>
								</li>
							{/each}
						</ul>
						<form
							onsubmit={(event: SubmitEvent) => {
								event.preventDefault();
								void add(todo.list.id);
							}}
						>
							<Input
								value={drafts[todo.list.id] ?? ''}
								oninput={(event: Event & { currentTarget: HTMLInputElement }) =>
									(drafts = { ...drafts, [todo.list.id]: event.currentTarget.value })}
								placeholder="Add an item…"
								class="h-8 text-[12.5px]"
								maxlength={500}
							/>
						</form>
					</section>
				{/each}
			</div>
		{/if}
	</Card.Content>
</Card.Root>
