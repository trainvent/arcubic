import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFile, mkdir, mkdtemp, readFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {delimiter, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const mode = process.argv[2] || 'dev';
if (!['dev', 'test', 'screenshots'].includes(mode)) throw new Error('Use dev, test or screenshots.');
const config = {
  manifest: join(root, 'ports/gpui/rust/Cargo.toml'),
  target: resolve(process.env.ARCUBIC_GPUI_TARGET_DIR || process.env.CARGO_TARGET_DIR || join(root, 'node_modules/.cache/arcubic-gpui-target')),
  output: join(root, 'ports/gpui/screenshots'),
  jobs: process.env.CARGO_BUILD_JOBS || '2',
  fonts: [
    join(root, 'node_modules/@fontsource/chakra-petch/files/chakra-petch-latin-400-normal.woff2'),
    join(root, 'node_modules/@fontsource/geist-mono/files/geist-mono-latin-400-normal.woff2'),
  ],
};
for (const font of config.fonts) await readFile(font);
const temporary = mode === 'screenshots' ? await mkdtemp(join(tmpdir(), 'arcubic-gpui-captures-')) : undefined;
let child;
let signal;
const stop = name => {
  signal = name;
  if (!child?.pid) return;
  if (process.platform === 'win32') child.kill(name);
  else {
    try {process.kill(-child.pid, name);} catch (error) {if (error.code !== 'ESRCH') throw error;}
  }
};
const interrupt = () => stop('SIGINT');
const terminate = () => stop('SIGTERM');
process.once('SIGINT', interrupt);
process.once('SIGTERM', terminate);
const common = ['--manifest-path', config.manifest, '--locked', '--target-dir', config.target, '--jobs', config.jobs];
async function cargo(args) {
  child = spawn('cargo', args, {
    cwd: root, detached: process.platform !== 'win32', stdio: 'inherit',
    env: {...process.env, ARCUBIC_GPUI_FONTS: config.fonts.join(delimiter)},
  });
  const [code, exitSignal] = await once(child, 'exit');
  child = undefined;
  if (code !== 0 || signal) throw new Error(`GPUI ${mode} failed (${exitSignal || signal || code}).`);
}
try {
  if (mode === 'test' || mode === 'screenshots') {
    await cargo(['test', ...common, '--lib', '--tests', '--example', 'sandbox', '--example', 'preview']);
  }
  if (mode === 'dev') await cargo(['run', ...common, '--example', 'sandbox']);
  if (mode === 'screenshots') {
    await cargo(['run', ...common, '--example', 'sandbox', '--', '--screenshots', temporary]);
    const files = ['sandbox-light.png', 'sandbox-dark.png'];
    for (const name of files) {
      const image = await readFile(join(temporary, name));
      if (!image.subarray(0, 8).equals(Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]))) throw new Error(`${name} is not a PNG capture.`);
      if (image.readUInt32BE(16) < 1000 || image.readUInt32BE(20) < 560) throw new Error(`${name} has unexpected dimensions.`);
    }
    await mkdir(config.output, {recursive: true});
    for (const name of files) await copyFile(join(temporary, name), join(config.output, name));
    console.log('Verified native captures saved to ports/gpui/screenshots/sandbox-{light,dark}.png');
  }
} finally {
  if (child) stop('SIGTERM');
  if (temporary) await rm(temporary, {recursive: true, force: true});
  process.removeListener('SIGINT', interrupt);
  process.removeListener('SIGTERM', terminate);
}
