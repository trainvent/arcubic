import assert from 'node:assert/strict';
import {spawn, execFileSync} from 'node:child_process';
import {once} from 'node:events';
import {copyFile, cp, mkdir, mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {chromium} from 'playwright-core';

const root = fileURLToPath(new URL('../', import.meta.url));
const config = {
  code: process.env.VSCODE_BIN || 'code',
  chrome: process.env.CHROME_BIN || '/usr/bin/google-chrome',
  cache: resolve(process.env.ARCUBIC_VSCODE_CACHE || join(root, 'node_modules/.cache/arcubic-vscode')),
  output: join(root, 'ports/vscode/screenshots'),
  viewport: {width: 1440, height: 900},
  timeout: 180_000,
  startupFile: 'src/design.ts',
  modes: ['dark', 'light'],
  stylesheet: join(root, 'ports/vscode/arcubic-vscode.css'),
  fonts: [
    {family: 'Chakra Petch', path: 'node_modules/@fontsource/chakra-petch/files/chakra-petch-latin-400-normal.woff2'},
    {family: 'Geist Mono', path: 'node_modules/@fontsource/geist-mono/files/geist-mono-latin-400-normal.woff2'},
  ],
};
const version = execFileSync(config.code, ['--version'], {encoding: 'utf8'}).trim().split(/\r?\n/);
const commit = version.find(line => /^[a-f0-9]{40}$/.test(line));
assert.ok(commit, 'The code CLI must report its version and server commit.');
const temporary = await mkdtemp(join(tmpdir(), 'arcubic-vscode-screenshots-'));
const workspace = join(temporary, 'Arcubic');
const serverData = join(temporary, 'server');
const captures = join(temporary, 'captures');
let server;
let browser;
let serverExit;
let interrupted;
const abort = new AbortController();
const onSignal = signal => {interrupted = signal; abort.abort(new Error(`Interrupted by ${signal}`));};
const onInterrupt = () => onSignal('SIGINT');
const onTerminate = () => onSignal('SIGTERM');
process.once('SIGINT', onInterrupt);
process.once('SIGTERM', onTerminate);

async function selectTheme(page, label) {
  await page.keyboard.press('Control+k');
  await page.keyboard.press('Control+t');
  await page.getByRole('option', {name: label, exact: true}).click();
}

try {
  await mkdir(join(workspace, 'src'), {recursive: true});
  await mkdir(join(workspace, '.vscode'));
  await mkdir(captures);
  await mkdir(config.cache, {recursive: true});
  await copyFile(join(root, 'src/core/design.ts'), join(workspace, config.startupFile));
  await copyFile(join(root, 'src/core/text-colors.ts'), join(workspace, 'src/text-colors.ts'));
  await writeFile(join(workspace, '.vscode/settings.json'), JSON.stringify({
    'editor.fontSize': 15,
    'editor.fontFamily': 'Geist Mono',
    'editor.minimap.enabled': false,
    'editor.wordWrap': 'on',
    'editor.stickyScroll.enabled': false,
    'editor.cursorBlinking': 'solid',
    'workbench.startupEditor': 'none',
    'workbench.secondarySideBar.defaultVisibility': 'hidden',
    'workbench.enableExperiments': false,
    'telemetry.telemetryLevel': 'off',
  }, null, 2));

  server = spawn(config.code, [
    'serve-web', '--host', '127.0.0.1', '--port', '0',
    '--commit-id', commit,
    '--server-data-dir', serverData,
    '--cli-data-dir', config.cache,
    '--default-folder', workspace,
    '--disable-telemetry',
  ], {cwd: root, detached: true, stdio: ['ignore', 'pipe', 'pipe']});
  serverExit = once(server, 'exit');
  const url = await new Promise((resolveURL, reject) => {
    const timer = setTimeout(() => reject(new Error('VS Code did not publish its local URL.')), config.timeout);
    const signalAbort = () => reject(abort.signal.reason);
    abort.signal.addEventListener('abort', signalAbort, {once: true});
    let output = '';
    function inspect(chunk) {
      output = (output + chunk.toString()).slice(-8192);
      const match = output.match(/Web UI available at (http:\/\/[^\s]+)/);
      if (match) {
        clearTimeout(timer);
        abort.signal.removeEventListener('abort', signalAbort);
        resolveURL(match[1]);
      }
    }
    server.stdout.on('data', inspect);
    server.stderr.on('data', inspect);
    server.once('error', error => {clearTimeout(timer); reject(error);});
    server.once('exit', code => {clearTimeout(timer); reject(new Error(`VS Code exited before startup (${code}).`));});
  });

  abort.signal.throwIfAborted();
  browser = await chromium.launch({executablePath: config.chrome, headless: true});
  abort.signal.throwIfAborted();
  const page = await browser.newPage({viewport: config.viewport, locale: 'en-US', reducedMotion: 'reduce'});
  page.setDefaultTimeout(30_000);
  abort.signal.addEventListener('abort', () => {void browser?.close();}, {once: true});
  console.log(`VS Code ${version[0]} (${commit}); ${await browser.version()}; ${config.viewport.width}×${config.viewport.height}`);
  await page.goto(url, {timeout: config.timeout});
  await page.locator('.monaco-workbench').waitFor({timeout: config.timeout});

  // Register the color definitions without running the desktop extension entry point.
  const extension = join(config.cache, 'serve-web', commit, 'extensions/theme-arcubic');
  const manifest = JSON.parse(await readFile(join(root, 'ports/vscode/package.json'), 'utf8'));
  delete manifest.main;
  delete manifest.activationEvents;
  delete manifest.icon;
  manifest.capabilities = {untrustedWorkspaces: {supported: true}};
  await mkdir(extension, {recursive: true});
  await cp(join(root, 'ports/vscode/themes'), join(extension, 'themes'), {recursive: true});
  await writeFile(join(extension, 'package.json'), JSON.stringify(manifest));
  await page.reload();
  await page.locator('.monaco-workbench').waitFor();
  const fontCSS = await Promise.all(config.fonts.map(async (font, index) => {
    const data = await readFile(join(root, font.path));
    const url = new URL(`/arcubic-preview-fonts/${index}.woff2`, page.url()).href;
    await page.route(url, route => route.fulfill({contentType: 'font/woff2', body: data}));
    return `@font-face{font-family:'${font.family}';font-style:normal;font-weight:400;src:url('${url}') format('woff2');font-display:block}`;
  }));
  await page.addStyleTag({content: fontCSS.join('\n')});
  await page.addStyleTag({path: config.stylesheet});
  await page.evaluate(families => Promise.all(families.map(family => document.fonts.load(`13px "${family}"`))), config.fonts.map(font => font.family));
  const banner = page.getByRole('button', {name: 'Close Banner', exact: true});
  if (await banner.isVisible()) await banner.click();
  const secondary = page.getByRole('button', {name: 'Toggle Secondary Side Bar (Ctrl+Alt+B)', exact: true});
  if (await secondary.getAttribute('aria-pressed') === 'true') await secondary.click();
  await page.keyboard.press('Control+p');
  const quickOpen = page.getByRole('textbox', {name: /Search files by name/});
  await quickOpen.fill(config.startupFile);
  await page.getByRole('option', {name: /design\.ts src/}).click();
  await page.getByRole('tab', {name: 'design.ts', exact: true}).waitFor();
  await page.getByRole('treeitem', {name: 'src', exact: true}).dblclick();
  await page.getByRole('treeitem', {name: 'design.ts', exact: true}).click();
  await page.getByRole('tab', {name: 'design.ts', exact: true}).dblclick();
  await page.keyboard.press('Control+p');
  await quickOpen.fill('src/text-colors.ts');
  await page.getByRole('option', {name: /text-colors\.ts src/}).click();
  await page.getByRole('tab', {name: 'text-colors.ts', exact: true}).dblclick();
  await page.getByRole('tab', {name: 'design.ts', exact: true}).click();
  await page.locator('.view-lines').getByText('export const typography = {', {exact: false}).waitFor();

  for (const mode of config.modes) {
    await selectTheme(page, `Arcubic ${mode === 'dark' ? 'Dark' : 'Light'}`);
    await page.waitForFunction(expected => document.querySelector('.monaco-workbench')?.className.includes(expected), `arcubic-${mode}-color-theme-json`);
    const theme = JSON.parse(await readFile(join(root, `ports/vscode/themes/arcubic-${mode}-color-theme.json`), 'utf8'));
    const background = await page.locator('.monaco-workbench').evaluate(element => getComputedStyle(element).getPropertyValue('--vscode-editor-background').trim());
    assert.equal(background.toLowerCase(), theme.colors['editor.background'].toLowerCase(), 'The real Arcubic editor background must be applied.');
    const keyword = theme.tokenColors.find(rule => rule.name === 'Keywords').settings.foreground;
    const rgb = keyword.slice(1).match(/.{2}/g).map(value => parseInt(value, 16));
    await page.waitForFunction(expected => {
      const token = [...document.querySelectorAll('.view-line span')].find(element => !element.childElementCount && element.textContent.trim().startsWith('export'));
      return token && getComputedStyle(token).color === `rgb(${expected.join(', ')})`;
    }, rgb);
    const interfaceStyle = await page.locator('.monaco-workbench').evaluate(element => {
      const inactive = element.querySelector('.tabs-container > .tab:not(.active)');
      const folder = element.querySelector('.monaco-tl-twistie.collapsible:not(.collapsed)');
      return {
        font: getComputedStyle(element).fontFamily,
        radius: getComputedStyle(element).getPropertyValue('--vscode-cornerRadius-medium').trim(),
        tabBevel: inactive && getComputedStyle(inactive).boxShadow,
        folderMarker: folder && getComputedStyle(folder, '::before').width,
      };
    });
    assert.ok(interfaceStyle.font.includes('Chakra Petch'), 'The Arcubic interface font must be applied.');
    assert.equal(interfaceStyle.radius, '0', 'The Arcubic surface geometry must be applied.');
    assert.ok(interfaceStyle.tabBevel && interfaceStyle.tabBevel !== 'none', 'Inactive tabs must have Arcubic bevels.');
    assert.equal(interfaceStyle.folderMarker, '3px', 'Expanded folders must use Arcubic markers.');
    if (await banner.isVisible()) await banner.click();
    await page.locator('.quick-input-widget').waitFor({state: 'hidden'});
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({path: join(captures, `arcubic-${mode}.png`), animations: 'disabled', caret: 'hide'});
    console.log(`Verified Arcubic ${mode}: editor content visible, correct colors, fonts, square surfaces, tab bevels and folder markers; screenshot captured.`);
  }
  await mkdir(config.output, {recursive: true});
  for (const mode of config.modes) await copyFile(join(captures, `arcubic-${mode}.png`), join(config.output, `arcubic-${mode}.png`));
  console.log('Updated ports/vscode/screenshots/arcubic-{dark,light}.png');
} finally {
  await browser?.close();
  if (server?.pid && server.exitCode === null) {
    try {process.kill(-server.pid, 'SIGTERM');} catch (error) {if (error.code !== 'ESRCH') throw error;}
    await Promise.race([serverExit, new Promise(resolve => setTimeout(resolve, 5000))]);
    try {process.kill(-server.pid, 'SIGKILL');} catch (error) {if (error.code !== 'ESRCH') throw error;}
  }
  await rm(temporary, {recursive: true, force: true});
  process.removeListener('SIGINT', onInterrupt);
  process.removeListener('SIGTERM', onTerminate);
  if (interrupted) process.exitCode = 1;
}
