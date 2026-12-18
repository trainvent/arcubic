import {useState, type CSSProperties} from 'react';
import {ArrowUpRight, ChevronRight, PanelLeft, Plus, Search, Settings2, X} from 'lucide-react';
import {Button, Switch} from './components';
import {Explorer} from './Explorer';
import type {Mode} from './palette';
import {projectLinks} from './site';
import gpuiDark from '../ports/gpui/screenshots/sandbox-dark.png';
import gpuiLight from '../ports/gpui/screenshots/sandbox-light.png';
import vscodeDark from '../ports/vscode/screenshots/arcubic-dark.png';
import vscodeLight from '../ports/vscode/screenshots/arcubic-light.png';

const copy = {
  title: 'One theme. A familiar feel.',
  intro: 'Quiet surfaces, tactile controls. Explore Arcubic across apps.',
  platforms: 'Choose an app',
  obsidian: 'Obsidian', gpui: 'GPUI Kit', vscode: 'VS Code',
  obsidianDescription: 'An interactive workspace study for notes, reading and everyday controls.',
  gpuiDescription: 'Native controls, tactile buttons and progress indicators in one workspace.',
  install: 'Use in Obsidian', guide: 'Get GPUI Kit components', source: 'Source on GitHub',
  previewLabel: 'Obsidian workspace study',
  workspace: 'Arcubic notes', search: 'Find a note…', newNote: 'New note', untitled: 'Untitled note',
  sidebar: 'Toggle file explorer', settings: 'Editor settings', closeSettings: 'Close editor settings',
  focus: 'Focus mode', lineWidth: 'Line width', reading: 'Reading', editing: 'Editing',
  editor: 'Note text', hint: 'Write something worth keeping…',
  noteLead: 'A small system for thoughtful work.',
  noteBody: 'Keep the structure clear. Use color with intent. Give a good idea room to grow.',
  callout: 'Start with what matters.', calloutBody: 'A note, a thought, a little room to focus.',
  defaultFile: 'Getting started', defaultPath: 'Arcubic/Guide/Getting started', tag: 'design',
  nativeAlt: 'Native Arcubic GPUI Kit sandbox with buttons, text input, selection controls, sliders and triangle indicators',
  nativeCaption: 'Captured automatically from the native GPUI Kit sandbox.',
  vscodeDescription: 'Square panels, raised tabs and a familiar editor.',
  vscodeInstall: 'Get the VS Code theme',
  vscodeAlt: 'VS Code with Arcubic fonts, square panels, raised tabs, folder markers and TypeScript editor',
  vscodeCaption: 'Arcubic colors and optional interface styles in VS Code for the Web.',
  vscodeSetup: 'Interface setup',
};
const workspaceDefaults = {lineWidth: 64, minLineWidth: 40, maxLineWidth: 80, sidebarMinWidth: 481};
const initialText = `${copy.noteLead}\n\n${copy.noteBody}`;

function NoteWorkspace() {
  const [query, setQuery] = useState('');
  const [path, setPath] = useState<string>(copy.defaultPath);
  const [file, setFile] = useState<string>(copy.defaultFile);
  const [reading, setReading] = useState(true);
  const [sidebar, setSidebar] = useState(() => window.matchMedia(`(min-width: ${workspaceDefaults.sidebarMinWidth}px)`).matches);
  const [settings, setSettings] = useState(false);
  const [focus, setFocus] = useState(false);
  const [width, setWidth] = useState<number>(workspaceDefaults.lineWidth);
  const [notes, setNotes] = useState<Record<string, string>>({});
  const text = notes[path] ?? initialText;
  return <section className="interface-workspace study study-bold" aria-label={copy.previewLabel}>
    <div className="study-toolbar">
      <button aria-label={copy.sidebar} aria-pressed={sidebar && !focus} onClick={() => {setSidebar(!(sidebar && !focus)); setFocus(false);}}><PanelLeft size={16}/></button>
      <span className="study-logotype">{copy.workspace}</span>
      <div className="workspace-actions"><button aria-label={copy.newNote} onClick={() => {setPath(copy.untitled); setFile(copy.untitled); setReading(false); setNotes(old => ({...old, [copy.untitled]: ''}));}}><Plus size={16}/></button><button aria-label={copy.settings} aria-expanded={settings} aria-controls="workspace-settings" onClick={() => setSettings(!settings)}><Settings2 size={16}/></button></div>
    </div>
    <div className="study-body" data-sidebar={sidebar && !focus}>
      <div className="study-sidebar" hidden={!sidebar || focus}>
        <div className="study-search"><Search size={14}/><input aria-label={copy.search} placeholder={copy.search} value={query} onChange={event => setQuery(event.target.value)}/></div>
        <Explorer query={query} selected={path} onSelect={next => {setPath(next); setFile(next.split('/').at(-1)!);}}/>
      </div>
      <div className="study-editor">
        <div className="study-tabs"><span className="workspace-document">{file}</span><button className={reading ? 'is-active' : ''} aria-pressed={reading} onClick={() => setReading(true)}>{copy.reading}</button><button className={!reading ? 'is-active' : ''} aria-pressed={!reading} onClick={() => setReading(false)}>{copy.editing}</button></div>
        <div className="study-content" style={{'--note-width': `${width}ch`} as CSSProperties}>
          <div className="workspace-note">
            <div className="study-breadcrumb">{path.split('/').slice(0, -1).map((part, index) => <span key={index}>{index > 0 && <ChevronRight size={10}/>} {part}</span>)}</div>
            <h2>{file}</h2>
            {reading ? <><div className="workspace-prose">{text.split('\n\n').map((paragraph, index) => <p key={index}>{paragraph}</p>)}</div><div className="study-callout"><div><strong>{copy.callout}</strong><p>{copy.calloutBody}</p></div></div><div className="study-tags"><span>{copy.tag}</span></div></> : <textarea className="workspace-text" aria-label={copy.editor} placeholder={copy.hint} value={text} onChange={event => setNotes(old => ({...old, [path]: event.target.value}))}/>}
          </div>
        </div>
      </div>
    </div>
    {settings && <div id="workspace-settings" className="study-settings"><div className="study-settings-title"><strong>{copy.settings}</strong><button className="workspace-close" aria-label={copy.closeSettings} onClick={() => setSettings(false)}><X size={14}/></button></div><div className="workspace-settings-grid"><label className="study-setting-row">{copy.focus}<Switch checked={focus} onCheckedChange={setFocus}/></label><label className="workspace-width"><span>{copy.lineWidth}<output>{width}ch</output></span><input aria-label={copy.lineWidth} className="study-range" type="range" min={workspaceDefaults.minLineWidth} max={workspaceDefaults.maxLineWidth} value={width} onChange={event => setWidth(Number(event.target.value))}/></label></div></div>}
  </section>;
}

const platforms = {
  obsidian: {label: copy.obsidian, description: copy.obsidianDescription, href: projectLinks.obsidian, action: copy.install},
  gpui: {label: copy.gpui, description: copy.gpuiDescription, href: projectLinks.gpui, action: copy.guide, images: {dark: gpuiDark, light: gpuiLight}, alt: copy.nativeAlt, caption: copy.nativeCaption},
  vscode: {label: copy.vscode, description: copy.vscodeDescription, href: projectLinks.vscode, action: copy.vscodeInstall, images: {dark: vscodeDark, light: vscodeLight}, alt: copy.vscodeAlt, caption: copy.vscodeCaption, setup: projectLinks.vscodeGuide},
};
type Platform = keyof typeof platforms;

export function InterfacePage({mode}: {mode: Mode}) {
  const [platform, setPlatform] = useState<Platform>('obsidian');
  const selected = platforms[platform];
  return <main className="interface-page">
    <div className="interface-intro"><h1>{copy.title}</h1><p>{copy.intro}</p></div>
    <div className="interface-selector"><div className="interface-apps" role="group" aria-label={copy.platforms}>{(Object.keys(platforms) as Platform[]).map(id => <button key={id} aria-pressed={platform === id} onClick={() => setPlatform(id)}>{platforms[id].label}</button>)}</div></div>
    <p className="interface-description">{selected.description}</p>
    <div hidden={platform !== 'obsidian'}><NoteWorkspace/></div>
    {'images' in selected && <figure className="interface-native"><img src={selected.images[mode]} alt={selected.alt}/><figcaption>{selected.caption}</figcaption></figure>}
    <div className="interface-bottom"><Button asChild variant="soft"><a href={selected.href}>{selected.action}<ArrowUpRight size={14}/></a></Button><a href={'setup' in selected ? selected.setup : projectLinks.source}>{'setup' in selected ? copy.vscodeSetup : copy.source}<ArrowUpRight size={14}/></a></div>
  </main>;
}
