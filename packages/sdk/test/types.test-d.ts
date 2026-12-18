import { describe, expectTypeOf, it } from 'vitest';
import type { z } from 'zod';

import { createLavaUpClient, type ErrorCode, isApiError } from '../src/index.ts';
import type { LiveEventName } from '../src/live/index.ts';
import type { Block, LoginResponse, TaskResponse, UpdateTaskRequest } from '../src/generated/rest/types.gen.ts';
import type { zBlock, zLoginResponse, zTaskResponse } from '../src/generated/rest/zod.gen.ts';

const client = createLavaUpClient({
  baseUrl: '/api/v1',
  auth: { kind: 'browser-cookie' },
  fetch: () => Promise.reject(new Error('no')),
});

describe('REST types', () => {
  it('infers results from the operation', () => {
    expectTypeOf(client.api.tasks.get).returns.resolves.toExtend<{ id: string; title: string }>();
    expectTypeOf(client.api.tasks.get).returns.resolves.toHaveProperty('archived_at').toEqualTypeOf<string | null>();
    expectTypeOf(client.api.tasks.update).parameter(1).toEqualTypeOf<UpdateTaskRequest>();
  });

  it('rejects wrong parameters', () => {
    // @ts-expect-error a task id is a string
    void client.api.tasks.get(42);
    // @ts-expect-error the body has no such field
    void client.api.tasks.update('id', { titel: 'typo' });
    expectTypeOf(client.api).not.toHaveProperty('projects');
  });

  it('keeps generated Zod schemas and types in step', () => {
    expectTypeOf<z.output<typeof zTaskResponse>['id']>().toEqualTypeOf<TaskResponse['id']>();
    expectTypeOf<z.output<typeof zLoginResponse>['status']>().toEqualTypeOf<LoginResponse['status']>();
  });

  it('narrows errors by code', () => {
    const error: unknown = null;
    if (isApiError(error, 'stale_version')) {
      expectTypeOf(error.code).toEqualTypeOf<ErrorCode>();
      expectTypeOf(error.fields).toEqualTypeOf<Readonly<Record<string, string>> | null>();
    }
    // @ts-expect-error not an error code
    isApiError(error, 'teapot');
  });
});

describe('RPC types', () => {
  it('infers inputs and results from the method name', async () => {
    const result = await client.live.call('docSubscribe', { pageId: 'p', connectionId: 'c' });
    expectTypeOf(result.sequence).toEqualTypeOf<bigint>();
    expectTypeOf(result.stateVector).toEqualTypeOf<Uint8Array>();
  });

  it('rejects unknown methods and wrong fields', () => {
    // @ts-expect-error there is no general RPC surface
    void client.live.call('projectsGet', {});
    // @ts-expect-error watch is a stream, not a unary call
    void client.live.call('watch', {});
    // @ts-expect-error pageId is a string
    void client.live.call('docUpdate', { pageId: 1, connectionId: 'c' });
  });
});

describe('live event types', () => {
  it('derives event names from the proto oneof, without heartbeat', () => {
    expectTypeOf<'heartbeat'>().not.toExtend<LiveEventName>();
    expectTypeOf<'taskChanged'>().toExtend<LiveEventName>();
    client.live.events.on('taskChanged', (event) => {
      expectTypeOf(event.payload.taskId).toEqualTypeOf<string>();
      expectTypeOf(event.occurredAt).toEqualTypeOf<string>();
    });
    // @ts-expect-error unknown event
    client.live.events.on('projectChanged', () => undefined);
    // @ts-expect-error heartbeats are internal
    client.live.events.on('heartbeat', () => undefined);
  });
});

describe('recursive and optional response types', () => {
  it('types block children as blocks, not any', () => {
    type Blocks = Awaited<ReturnType<typeof client.api.docs.getPagesBlocks>>['blocks'];
    type Children = NonNullable<Blocks[number]['children']>;
    expectTypeOf<Children[number]>().toEqualTypeOf<Block>();
    expectTypeOf<Children[number]>().not.toBeAny();
  });

  it('lets blocks read from the API be written back unchanged', async () => {
    const read = await client.api.docs.getPagesBlocks('page');
    expectTypeOf(client.api.docs.replace).toBeCallableWith('page', { version: read.version, blocks: read.blocks });
  });

  it('keeps optional response fields exact (absent, never undefined)', () => {
    type Attrs = NonNullable<Block['attrs']>;
    expectTypeOf<z.output<typeof zBlock>>().toEqualTypeOf<Block>();
    expectTypeOf<Attrs['level']>().toEqualTypeOf<number | null | undefined>();
  });
});
