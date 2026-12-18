// one-off: patch live.binpb and regenerate TS without buf
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { create, fromBinary, toBinary } from '@bufbuild/protobuf';
import {
  FileDescriptorSetSchema, DescriptorProtoSchema, FieldDescriptorProtoSchema,
  FieldDescriptorProto_Type, FieldDescriptorProto_Label, CodeGeneratorRequestSchema, CodeGeneratorResponseSchema,
} from '@bufbuild/protobuf/wkt';

const root = process.argv[2];
const binpb = join(root, 'backend/proto/live.binpb');
const set = fromBinary(FileDescriptorSetSchema, readFileSync(binpb));
const events = set.file.find((f) => f.name === 'lavaup/live/v1/live_events.proto')!;
const live = set.file.find((f) => f.name === 'lavaup/live/v1/live.proto')!;
const str = (name: string, number: number, jsonName: string) => create(FieldDescriptorProtoSchema, {
  name, number, jsonName, type: FieldDescriptorProto_Type.STRING, label: FieldDescriptorProto_Label.OPTIONAL });
if (!events.messageType.some((m) => m.name === 'ChatMessageEvent')) {
  events.messageType.push(create(DescriptorProtoSchema, { name: 'ChatMessageEvent', field: [
    str('channel_id', 1, 'channelId'), str('message_id', 2, 'messageId'), str('workspace_id', 3, 'workspaceId'),
    create(FieldDescriptorProtoSchema, { name: 'change', number: 4, jsonName: 'change', type: FieldDescriptorProto_Type.ENUM,
      typeName: '.lavaup.live.v1.ChangeKind', label: FieldDescriptorProto_Label.OPTIONAL }),
  ] }));
  events.messageType.push(create(DescriptorProtoSchema, { name: 'ChatTypingEvent', field: [
    str('channel_id', 1, 'channelId'), str('user_id', 2, 'userId') ] }));
  const env = live.messageType.find((m) => m.name === 'EventEnvelope')!;
  const sample = env.field.find((f) => f.number === 13)!;
  const msg = (name: string, number: number, jsonName: string, type: string) => create(FieldDescriptorProtoSchema, {
    name, number, jsonName, type: FieldDescriptorProto_Type.MESSAGE, typeName: type,
    label: FieldDescriptorProto_Label.OPTIONAL, oneofIndex: sample.oneofIndex });
  env.field.push(msg('chat_message', 14, 'chatMessage', '.lavaup.live.v1.ChatMessageEvent'));
  env.field.push(msg('chat_typing', 15, 'chatTyping', '.lavaup.live.v1.ChatTypingEvent'));
  writeFileSync(binpb, toBinary(FileDescriptorSetSchema, set));
}
const request = create(CodeGeneratorRequestSchema, {
  fileToGenerate: set.file.filter((f) => f.name.startsWith('lavaup/')).map((f) => f.name),
  parameter: 'target=ts,import_extension=ts', protoFile: set.file,
});
const sdk = join(root, 'packages/sdk'); const outRoot = process.argv[3] ?? sdk;
const out = spawnSync(join(sdk, 'node_modules/.bin/protoc-gen-es'), { input: toBinary(CodeGeneratorRequestSchema, request) });
if (out.status !== 0) { console.error(out.stderr.toString()); process.exit(1); }
const response = fromBinary(CodeGeneratorResponseSchema, out.stdout);
if (response.error) { console.error(response.error); process.exit(1); }
for (const file of response.file) {
  const path = join(outRoot, 'src/generated/proto', file.name);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, file.content);
  console.log('wrote', file.name);
}
