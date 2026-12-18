import type { TaskPriority } from '@lavaup/sdk/rest';

export const PRIORITY_LABELS: Readonly<Record<TaskPriority, string>> = {
	urgent: 'Urgent',
	high: 'High',
	normal: 'Normal',
	low: 'Low'
};
