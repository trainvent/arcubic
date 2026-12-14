#!/usr/bin/env python3
"""Package explicitly allowlisted public artifacts; never the personal font build."""
import json, pathlib, shutil, subprocess, zipfile
root = pathlib.Path(__file__).resolve().parents[1]
version = json.loads((root / 'manifest.json').read_text())['version']
tag = version
out = root / 'dist/releases' / version
out.mkdir(parents=True, exist_ok=True)
# Drop obsolete duplicate downloads when rebuilding an existing output folder.
for name in ('arcubic-tokens.css', 'SHA256SUMS'):
    (out / name).unlink(missing_ok=True)
def git(*args):
    return subprocess.run(['git', *args], cwd=root, capture_output=True, text=True, check=True).stdout.strip()
# What's new: every commit since the previous version tag, without the version bumps.
previous = git('describe', '--tags', '--abbrev=0', '--exclude', tag, '--match', '[0-9]*', 'HEAD')
subjects = [s for s in git('log', '--format=%s', f'{previous}..HEAD').splitlines() if not s.startswith('Release ')]
changes = '\n'.join(f'- {s}' for s in reversed(subjects)) or '- Maintenance release.'
notes = (root / 'docs/release-notes.md').read_text().replace('{version}', version).replace('{changes}', changes)
# Outside the asset folder, which is uploaded as a whole.
(root / 'dist/releases' / f'{version}-notes.md').write_text(notes)
source = root / 'ports/obsidian'
css = (source / 'theme.css').read_text()
if 'font/opentype;base64' in css or "font-family:'Nippo';font-weight:200 700" in css:
    raise SystemExit('Refusing to package a private interface font.')
archive = out / f'arcubic-obsidian-{tag}.zip'
files = {
    'Arcubic/theme.css': source / 'theme.css',
    'Arcubic/manifest.json': source / 'manifest.json',
    'Arcubic/README.md': root / 'README.md',
    'Arcubic/LICENSE': root / 'LICENSE',
    'Arcubic/TRADEMARKS.md': root / 'TRADEMARKS.md',
    'Arcubic/THIRD_PARTY_NOTICES.md': root / 'THIRD_PARTY_NOTICES.md',
}
for font_license in sorted((source / 'licenses').glob('*OFL.txt')):
    files[f'Arcubic/licenses/{font_license.name}'] = font_license
with zipfile.ZipFile(archive, 'w', compression=zipfile.ZIP_DEFLATED) as z:
    for name, path in files.items():
        info = zipfile.ZipInfo(name, (2026, 10, 28, 0, 0, 0))
        info.compress_type = zipfile.ZIP_DEFLATED
        info.external_attr = 0o100644 << 16
        z.writestr(info, path.read_bytes())
    info = zipfile.ZipInfo('Arcubic/RELEASE.md', (2026, 10, 28, 0, 0, 0))
    info.compress_type = zipfile.ZIP_DEFLATED
    info.external_attr = 0o100644 << 16
    z.writestr(info, notes)
for file in [source / 'theme.css', source / 'manifest.json', root / 'ports/terminal/arcubic-dark.Xresources']:
    shutil.copy2(file, out / file.name)
# Ship the independently installable React package with the same release.
web_package = root / 'dist' / f'trainvent-arcubic-{version}.tgz'
if not web_package.exists():
    raise SystemExit('Build the React archive with npm run pack:react first.')
shutil.copy2(web_package, out / web_package.name)
vscode_package = root / 'dist' / f'arcubic-vscode-{version}.vsix'
if not vscode_package.exists():
    raise SystemExit('Build the VS Code extension with npm run pack:vscode first.')
shutil.copy2(vscode_package, out / vscode_package.name)
shutil.copy2(root / 'ports/vscode/arcubic-vscode.css', out / 'arcubic-vscode.css')
# Keep the GPUI download self-contained and limited to public theme/component files.
gpui = root / 'ports/gpui'
gpui_files = {
    'Arcubic/arcubic.json': gpui / 'arcubic.json',
    'Arcubic/README.md': gpui / 'README.md',
    'Arcubic/LICENSE': root / 'LICENSE',
    'Arcubic/TRADEMARKS.md': root / 'TRADEMARKS.md',
}
crate = gpui / 'rust'
for name in ('Cargo.toml', 'Cargo.lock', 'README.md', 'LICENSE', 'TRADEMARKS.md'):
    gpui_files[f'Arcubic/rust/{name}'] = crate / name
for pattern in ('src/*.rs', 'tests/*.rs', 'examples/*.rs', 'assets/*.json'):
    for path in sorted(crate.glob(pattern)):
        gpui_files[f'Arcubic/rust/{path.relative_to(crate).as_posix()}'] = path
for screenshot in sorted((gpui / 'screenshots').glob('*.png')):
    gpui_files[f'Arcubic/screenshots/{screenshot.name}'] = screenshot
with zipfile.ZipFile(out / f'arcubic-gpui-{tag}.zip', 'w', compression=zipfile.ZIP_DEFLATED) as z:
    for name, path in gpui_files.items():
        info = zipfile.ZipInfo(name, (2026, 10, 28, 0, 0, 0))
        info.compress_type = zipfile.ZIP_DEFLATED
        info.external_attr = 0o100644 << 16
        z.writestr(info, path.read_bytes())
for screenshot in sorted((gpui / 'screenshots').glob('*.png')):
    shutil.copy2(screenshot, out / screenshot.name)
assets = sorted(p for p in out.iterdir() if p.is_file())
print(f'Packaged {archive.name} and {len(assets)-1} companion assets in {out}')
