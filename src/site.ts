export const siteNavigation = [
  {page: 'styles', href: '#styles', label: 'Interface'},
  {page: 'components', href: '#components', label: 'Components'},
  {page: 'web', href: '#web', label: 'Palette'},
  {page: 'terminal', href: '#terminal', label: 'Terminal'},
] as const;
export type Page = typeof siteNavigation[number]['page'];
export function pageFromHash(hash: string): Page {
  return siteNavigation.find(item => hash === item.href || hash.startsWith(`${item.href}/`))?.page ?? 'styles';
}
export const siteCopy = {
  navigation: 'Arcubic',
  paletteTitle: 'The palette',
  colorScales: 'Color scales',
  exportCSS: 'Export CSS',
  componentsTitle: 'Components',
  componentsIntro: 'Find a control, try its states, and see how it behaves.',
};
export const projectLinks = {
  source: 'https://github.com/trainvent/arcubic',
  releases: 'https://github.com/trainvent/arcubic/releases/latest',
  obsidian: 'obsidian://show-theme?name=Arcubic',
  gpui: 'https://github.com/trainvent/arcubic/tree/main/ports/gpui/rust',
  vscode: 'https://marketplace.visualstudio.com/items?itemName=trainvent.arcubic',
  vscodeGuide: 'https://github.com/trainvent/arcubic/blob/main/ports/vscode/README.md#raised-buttons-and-the-triangle-loader-optional',
};
