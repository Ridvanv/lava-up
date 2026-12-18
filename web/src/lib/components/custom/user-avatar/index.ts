/**
 * UserAvatar — initials on a stable per-user colour. Sizes: xs (20 px, tables) | sm (24 px) | default (28 px).
 * AvatarStack — overlapping avatars, "+N" after `max`, dashed placeholder when empty.
 * <AvatarStack people={task.assignees} />
 */
export { default as UserAvatar } from './user-avatar.svelte';

export { default as AvatarStack } from './avatar-stack.svelte';

export { userAvatarVariants, avatarTone, type UserAvatarSize } from './user-avatar-variants';
