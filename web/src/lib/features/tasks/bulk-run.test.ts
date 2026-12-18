import { describe, expect, it, vi } from 'vitest';
import { makeTask } from '#lib/testing/fixtures.js';

vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
const { runBulk } = await import('./bulk-run');

describe('runBulk', () => {
	it('runs every task, at most 4 at once, and counts failures', async () => {
		let running = 0;
		let peak = 0;
		const tasks = Array.from({ length: 9 }, (_, index) => makeTask({ id: String(index) }));
		const failed = await runBulk(
			tasks,
			async (task) => {
				running += 1;
				peak = Math.max(peak, running);
				await new Promise((resolve) => setTimeout(resolve, 5));
				running -= 1;
				if (task.id === '3') throw new Error('nope');
			},
			'updated'
		);

		expect(failed).toBe(1);
		expect(peak).toBe(4);
	});
});
