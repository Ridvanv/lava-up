import { toast } from 'svelte-sonner';
import type { TaskResponse } from '@lavaup/sdk/rest';

/**
 * Applies one action to many tasks: there is no bulk endpoint, so one request per task, at most 4 in
 * parallel, then one summary toast ("8 updated, 1 failed").
 */
export async function runBulk(
	tasks: readonly TaskResponse[],
	action: (task: TaskResponse) => Promise<unknown>,
	verb: string
): Promise<number> {
	let failed = 0;
	const queue = [...tasks];
	const worker = async (): Promise<void> => {
		for (let task = queue.shift(); task !== undefined; task = queue.shift()) {
			try {
				await action(task);
			} catch {
				failed += 1;
			}
		}
	};

	await Promise.all(Array.from({ length: Math.min(4, tasks.length) }, worker));
	const done = tasks.length - failed;

	if (failed === 0) toast.success(`${String(done)} ${verb}`);
	else toast.error(`${String(done)} ${verb}, ${String(failed)} failed`);

	return failed;
}
