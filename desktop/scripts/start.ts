/** `pnpm desktop:start`: runs the built app (see electron-binary.ts for why not plain `electron .`). */
import { spawn } from 'node:child_process';
import { electronBinary } from './electron-binary.ts';

const child = spawn(electronBinary(), ['.'], { stdio: 'inherit' });
child.on('exit', (code) => process.exit(code ?? 0));
