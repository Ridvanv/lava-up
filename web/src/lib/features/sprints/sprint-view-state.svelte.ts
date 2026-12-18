import type { PointLockResponse, TaskResponse } from '@lavaup/sdk/rest';
import type {
	Calculation,
	ColumnId,
	ColumnSort,
	HideableColumn,
	SortDirection
} from './sprint-list';
import { matchesAssignees, matchesEpics } from './sprint-list';

/** What a points lock covers: one sprint, or a space's backlog (its lists' tasks in no sprint). */
export type PointLockTarget =
	| { readonly kind: 'sprint'; readonly sprintId: string; readonly groupId: string }
	| {
			readonly kind: 'backlog';
			readonly workspaceId: string;
			readonly groupIds: readonly string[];
	  };

export type QuickFilter = 'all' | 'unassigned' | 'unestimated';

/** List-view settings: per-column options, filters, collapsed groups. In memory in v1 (Q2). */
export class SprintViewState {
	hidden = $state<HideableColumn[]>([]);

	/** `hidden`: columns off by default (the sprint List hides "Sprints"; the backlog shows it). */
	/** A task's loaded subtasks at any depth, for the assignee filter (set by the page). */
	descendantsOf: (taskId: string) => readonly TaskResponse[] = () => [];

	constructor(options: { hidden?: readonly HideableColumn[] } = {}) {
		this.hidden = [...(options.hidden ?? [])];
	}

	calculations = $state<Record<ColumnId, Calculation>>({
		name: 'none',
		status: 'none',
		list: 'none',
		group: 'none',
		sprint: 'none',
		epic: 'none',
		assignee: 'none',
		due: 'none',
		priority: 'none',
		points: 'none' // chosen per column from the footer's "Calculate" menu (ClickUp style)
	});
	sort = $state<ColumnSort | null>(null);
	collapsed = $state<string[]>([]);
	filter = $state<QuickFilter>('all');
	/** User ids picked in the Filter menu: a task passes when one of them is assigned. */
	assignees = $state<string[]>([]);
	/** Epic ids to show (`NO_EPIC` for tasks without one); empty shows every task. */
	epics = $state<string[]>([]);
	query = $state('');
	showCompleted = $state(true);
	/** Selected task ids (row checkboxes). */
	selected = $state<string[]>([]);
	/** Status whose inline "Add Task" row is open. */
	addingIn = $state<string | null>(null);

	setSelected(ids: readonly string[], selected: boolean): void {
		const others = this.selected.filter((id) => !ids.includes(id));

		this.selected = selected ? [...others, ...ids] : others;
	}

	/** Extra trailing column with the grouping field's pill (backlog). */
	groupColumn = $state(false);

	/**
	 * The sprint whose points column can be locked (set by the sprint layout; `null` elsewhere, such as
	 * the backlog), its current lock, and who is looking.
	 */
	pointLockTarget = $state<PointLockTarget | null>(null);
	pointLock = $state<PointLockResponse | null>(null);
	viewerId = $state<string | null>(null);

	/** The points are locked and hidden from the viewer: the column stays, its values do not show. */
	get pointsHidden(): boolean {
		return (
			this.pointLock !== null &&
			this.viewerId !== null &&
			this.pointLock.hidden_from.includes(this.viewerId)
		);
	}

	isVisible(column: ColumnId): boolean {
		if (column === 'group') return this.groupColumn;

		return column === 'name' || !this.hidden.includes(column);
	}

	setHidden(column: HideableColumn, hidden: boolean): void {
		const others = this.hidden.filter((item) => item !== column);

		this.hidden = hidden ? [...others, column] : others;
	}

	setCalculation(column: ColumnId, calculation: Calculation): void {
		this.calculations = { ...this.calculations, [column]: calculation };
	}

	setSort(column: ColumnId, direction: SortDirection | null): void {
		this.sort = direction === null ? null : { column, direction };
	}

	isCollapsed(statusId: string): boolean {
		return this.collapsed.includes(statusId);
	}

	toggleCollapsed(statusId: string): void {
		this.collapsed = this.isCollapsed(statusId)
			? this.collapsed.filter((id) => id !== statusId)
			: [...this.collapsed, statusId];
	}

	/** Collapses every group in `ids` (the settings menu's "Collapse all groups"). */
	collapseAll(ids: readonly string[]): void {
		this.collapsed = [...ids];
	}

	expandAll(): void {
		this.collapsed = [];
	}

	toggleFilter(filter: Exclude<QuickFilter, 'all'>): void {
		this.filter = this.filter === filter ? 'all' : filter;
	}

	toggleAssignee(userId: string): void {
		this.assignees = this.assignees.includes(userId)
			? this.assignees.filter((id) => id !== userId)
			: [...this.assignees, userId];
	}

	toggleEpic(epicId: string): void {
		this.epics = this.epics.includes(epicId)
			? this.epics.filter((id) => id !== epicId)
			: [...this.epics, epicId];
	}

	/** Back to every task: the quick, assignee and epic filters (the search box keeps its text). */
	clearFilters(): void {
		this.filter = 'all';
		this.assignees = [];
		this.epics = [];
	}

	matches(task: TaskResponse): boolean {
		if (!this.showCompleted && task.status.category === 'completed') return false;
		if (this.filter === 'unassigned' && task.assignees.length > 0) return false;
		if (this.filter === 'unestimated' && task.story_points !== null) return false;
		if (!matchesAssignees(task, this.assignees, this.descendantsOf(task.id))) return false;
		if (!matchesEpics(task, this.epics)) return false;
		const query = this.query.trim().toLowerCase();

		return (
			query === '' ||
			task.title.toLowerCase().includes(query) ||
			task.key.toLowerCase().includes(query)
		);
	}
}
