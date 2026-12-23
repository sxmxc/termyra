import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { sourceClient } from './src/lib/client-release.mjs';

export default defineConfig({
  vite: { define: { 'import.meta.env.SOURCE_CLIENT': JSON.stringify(sourceClient) } },
  site: 'https://sxmxc.github.io',
  base: '/termyra',
  trailingSlash: 'always',
  redirects: {
    '/authoring': 'https://github.com/sxmxc/termyra/blob/main/content/README.md',
    '/contributing': 'https://github.com/sxmxc/termyra/blob/main/CONTRIBUTING.md',
    '/development': 'https://github.com/sxmxc/termyra/blob/main/docs/development.md',
    '/website': 'https://github.com/sxmxc/termyra/blob/main/docs/website.md',
  },
  integrations: [starlight({
    title: 'Termyra',
    social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/sxmxc/termyra' }],
    customCss: ['./src/styles/custom.css'],
    sidebar: [
      { label: 'Getting Started', items: [
        'start', { label: 'Install the native client', link: '/install/' },
        'accounts', 'first-adventure',
      ] },
      { label: 'Interface Guide', collapsed: true, items: [{ autogenerate: { directory: 'interface' } }] },
      { label: 'Playing Termyra', collapsed: true, items: [{ autogenerate: { directory: 'playing' } }] },
      { label: 'Game Wiki', collapsed: true, items: [
        { label: 'Wiki Home', slug: 'reference' },
        'characters', 'world/locations', 'quests', 'world',
        { label: 'Character Development', collapsed: true, items: [
          'reference/races', 'reference/classes', 'reference/specializations',
          'reference/backgrounds', 'reference/traits', 'reference/skills',
          'reference/proficiencies', 'reference/advancement',
        ] },
        'reference/abilities', 'reference/equipment', 'reference/unique',
        'reference/forge', 'items', 'reference/families', 'reference/enemies',
        'reference/conditions', { label: 'Game Mechanics', slug: 'reference/rules' },
      ] },
      { label: 'Self-Hosting', collapsed: true, items: [
        'self-hosting', 'configuration', 'networking', 'certificates', 'commands', 'updates', 'backups',
      ] },
    ],
  })],
});
