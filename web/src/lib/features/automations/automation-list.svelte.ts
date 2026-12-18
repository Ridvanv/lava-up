import type { AutomationResponse } from '@lavaup/sdk/rest';
import { toast } from 'svelte-sonner';
import { describeApiError } from '#lib/features/sprints/describe-error.js';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';

/** Automations shown in one place (the popover or the manager page): on/off and delete. */
export class AutomationList {
	items = $state<AutomationResponse[]>([]);
	/** Ids being deleted, so their row can show it. */
	removing = $state<string[]>([]);

	readonly #app: AppProviderClass;

	constructor(app: AppProviderClass, initial: readonly AutomationResponse[] = []) {
		this.#app = app;
		this.items = [...initial];
	}

	hydrate(items: readonly AutomationResponse[]): void {
		this.items = [...items];
	}

	/** Optimistic, rolled back with a toast if the server says no. */
	async setEnabled(automation: AutomationResponse, enabled: boolean): Promise<void> {
		this.#replace(automation.id, { ...automation, enabled });
		try {
			await this.#app.api.automations.setEnabled(automation.id, { enabled });
		} catch (problem) {
			this.#replace(automation.id, automation);
			toast.error(describeApiError(problem, 'Could not change the automation.'));
		}
	}

	/** Deletes for good (after the caller confirmed). Returns whether it is gone. */
	async remove(automation: AutomationResponse): Promise<boolean> {
		this.removing = [...this.removing, automation.id];
		try {
			await this.#app.api.automations.delete(automation.id);
			this.items = this.items.filter((item) => item.id !== automation.id);
			toast.success(`“${automation.name}” deleted`);

			return true;
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not delete the automation.'));

			return false;
		} finally {
			this.removing = this.removing.filter((id) => id !== automation.id);
		}
	}

	#replace(id: string, next: AutomationResponse): void {
		this.items = this.items.map((item) => (item.id === id ? next : item));
	}
}
