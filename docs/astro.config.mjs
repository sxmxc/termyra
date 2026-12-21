import { sourceClient } from './src/lib/client-release.mjs';
import { defineConfig } from 'astro/config';
import { unified } from '@astrojs/markdown-remark';
import starlight from '@astrojs/starlight';
import { visit } from 'unist-util-visit';
import { dirname, relative, resolve } from 'node:path';
import { guides } from './src/lib/guides.mjs';

const repo = 'https://github.com/sxmxc/termyra';
const base = '/termyra';

// Preserve GitHub and offline archive links in the original Markdown.
function guideLinks() {
  return (tree, file) => {
    const source = relative('.', file.path).replaceAll('\\', '/');
    visit(tree, "image", node => {
      if (node.url.includes("/public/")) node.url = base + "/" + node.url.split("/public/")[1];
    });
    visit(tree, 'link', node => {
      node.url = node.url.replace(/^https:\/\/sxmxc\.github\.io\/termyra\//, base + '/');
    });
    if (!Object.hasOwn(guides, source)) return;
    if (tree.children[0]?.depth === 1) tree.children.shift();
    visit(tree, 'link', node => {
      if (/^(#|https?:|\/)/.test(node.url)) return;
      const [path, hash] = node.url.split('#');
      const target = resolve(dirname(file.path), path);
      const key = relative('.', target).replaceAll('\\', '/');
      const route = key === 'src/content/docs/website.md' ? 'website' : guides[key];
      node.url = (route ? base + '/' + route + '/' :
        repo + (path.endsWith('/') ? '/tree/main/' : '/blob/main/') +
        relative('..', target).replaceAll('\\', '/')) + (hash ? '#' + hash : '');
    });
  };
}

const link = (label, slug) => ({ label, link: '/' + slug + '/' });
const topic = (label, id) => ({ label, link: '/playing/#' + id });
const ref = (label, slug) => link(label, 'reference/' + slug);

export default defineConfig({
  vite: { define: { 'import.meta.env.SOURCE_CLIENT': JSON.stringify(sourceClient) } },
  site: 'https://sxmxc.github.io',
  base,
  trailingSlash: 'always',
  markdown: { processor: unified({ remarkPlugins: [guideLinks] }) },
  integrations: [starlight({
    title: 'Termyra',
    social: [{ icon: 'github', label: 'GitHub', href: repo }],
    customCss: ['./src/styles/custom.css'],
    sidebar: [
      { label: 'Player Guide', items: [
        link('Getting started', 'start'), link('Install the native client', 'install'),
        topic('Connecting to a server', 'connecting-to-a-server'),
        topic('Accounts and realms', 'account-and-realm-access'),
        topic('Character creation', 'create-and-manage-characters'),
        topic('First expedition', 'first-expedition'), topic('Exploration', 'exploration-commands'),
        topic('Combat', 'tactical-combat'), topic('Companions', 'company'),
        topic('Inventory and equipment', 'inventory-and-loot'),
        topic('Recovery and conditions', 'recovery'), topic('Controls', 'display-and-navigation'),
      ] },
      { label: 'World', items: [
        link('Termyra and the Blackward March', 'world/termyra'),
        link('Lastbridge and the Tin Bell', 'world/tin-bell'),
        link('Trade, magic and faith', 'world/trade'),
        link('Avarren and the Closing', 'world/avarren'),
      ] },
      { label: 'Game Reference', items: [
        link('Reference index', 'reference'), ref('Rules and rolls', 'rules'),
        ref('Classes', 'classes'), ref('Specializations', 'specializations'),
        ref('Abilities', 'abilities'), ref('Races', 'races'), ref('Backgrounds', 'backgrounds'),
        ref('Starting traits', 'traits'), ref('Skills', 'skills'), ref('Proficiencies', 'proficiencies'),
        ref('Equipment', 'equipment'), ref('Generated equipment', 'forge'),
        ref('Conditions and effects', 'conditions'), ref('Enemies (spoilers)', 'enemies'),
        ref('Dungeon families (spoilers)', 'families'), ref('Advancement', 'advancement'),
      ] },
      { label: 'Self-Hosting', items: [
        link('Installation and operations', 'self-hosting'), link('Configuration', 'configuration'),
        link('Certificates', 'certificates'), link('Command reference', 'commands'),
      ] },
      { label: 'Development', items: [
        link('Contributing', 'contributing'), link('Development workflow', 'development'),
        link('Content authoring', 'authoring'), link('Documentation website', 'website'),
      ] },
    ],
  })],
});
