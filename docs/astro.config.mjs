import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { sourceClient } from './src/lib/client-release.mjs';

export default defineConfig({
  vite: { define: { 'import.meta.env.SOURCE_CLIENT': JSON.stringify(sourceClient) } },
  site: 'https://sxmxc.github.io',
  base: '/termyra',
  trailingSlash: 'always',
  integrations: [starlight({
    title: 'Termyra',
    social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/sxmxc/termyra' }],
    customCss: ['./src/styles/custom.css'],
    sidebar: [
      { label: 'Getting Started', items: [
        'start', { label: 'Install the native client', link: '/install/' },
        'accounts', 'first-adventure',
      ] },
      { label: 'Playing Termyra', collapsed: true, items: [
        { autogenerate: { directory: 'playing' } },
        { label: 'Illustrated interface guide', collapsed: true, items: [{ autogenerate: { directory: 'interface' } }] },
      ] },
      { label: 'Game Wiki', collapsed: true, items: [
        { label: 'Wiki Home', slug: 'reference' }, 'characters',
        { label: 'Places', collapsed: true, items: [
          'world/atlas', 'world/march', { label: 'Settlements and establishments', slug: 'world/locations' },
          'world/underground',
        ] },
        { label: 'Quests and adventures', collapsed: true, items: [
          'quests', 'quests/roads',
          { label: 'Personal campaigns', link: '/quests/#class-campaigns' },
          { label: 'Side quests', link: '/quests/#other-quests' },
          'quests/fieldwork', { label: 'Procedural adventures', link: '/quests/#procedural-adventures' },
        ] },
        { label: 'Creatures and enemies', collapsed: true, items: [
          'world/wild', 'reference/families', 'reference/enemies',
        ] },
        { label: 'Items and equipment', collapsed: true, items: [
          'items', 'world/relics', 'reference/equipment', 'reference/unique', 'reference/forge',
        ] },
        { label: 'Character Development', collapsed: true, items: [
          'reference/races', 'reference/classes', 'reference/specializations',
          'reference/backgrounds', 'reference/traits', 'reference/skills',
          'reference/proficiencies', 'reference/advancement',
        ] },
        { label: 'Abilities and conditions', collapsed: true, items: ['reference/abilities', 'reference/conditions'] },
        { label: 'World and lore', collapsed: true, items: [
          'world', 'world/history', 'world/culture', { label: 'Organizations', link: '/world/#factions-and-organizations' },
          'world/faith', 'world/burial', 'world/magic', 'world/schools',
        ] },
        { label: 'Game Mechanics', slug: 'reference/rules' },
      ] },
      { label: 'Self-Hosting', collapsed: true, items: [
        'self-hosting', 'configuration', 'networking', 'certificates', 'moderation', 'updates', 'backups', 'commands',
      ] },
      { label: 'Creating Content', collapsed: true, items: [
        'authoring', 'authoring/catalogue', 'authoring/characters', 'authoring/items', 'authoring/enemies',
        'authoring/dialogue', 'authoring/quests', 'authoring/expeditions', 'authoring/dungeon-master',
        'authoring/contracts', 'authoring/validation',
      ] },
      { label: 'Development', collapsed: true, items: [
        'development', 'contributing', 'development/setup', 'development/architecture', 'development/rpg-engine',
        'development/security', 'development/client', 'development/testing',
        'development/commands', 'development/releases', 'website',
      ] },
    ],
  })],
});
