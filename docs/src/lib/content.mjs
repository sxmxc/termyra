import { lstatSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';

// Astro runs in docs/. Read only the directories used by crates/content/src.
const root = resolve('../content');
function check(path, directory = false) {
  const parts = path.split('/');
  let current = root;
  if (!lstatSync(root).isDirectory()) throw Error('Invalid content root');
  for (const [i, part] of parts.entries()) {
    if (!part || part === '..' || part === '.') throw Error('Invalid path ' + path);
    current = resolve(current, part);
    const stat = lstatSync(current);
    const folder = directory || i < parts.length - 1;
    const valid = folder ? stat.isDirectory() :
      stat.isFile() && part.endsWith('.json') && stat.size <= 1048576;
    if (!valid) {
      throw Error('Invalid content path ' + path);
    }
  }
  return current;
}

function read(path) {
  try {
    return JSON.parse(readFileSync(check(path), 'utf8'));
  } catch (cause) {
    throw Error('Cannot read content/' + path, { cause });
  }
}

function files(dir) {
  const paths = readdirSync(check(dir, true)).sort();
  if (!paths.length) throw Error('Empty content/' + dir);
  return paths.map(name => dir + '/' + name);
}

export function required(value, context) {
  if (value == null || value === '') throw Error('Missing ' + context);
  return value;
}

export function index(rows, kind, key = 'id') {
  const entries = new Map();
  for (const row of rows) {
    const id = required(row[key], kind + ' ' + key);
    if (!/^[a-z0-9_]+$/.test(id) || entries.has(id)) throw Error('Invalid or duplicate ' + kind + ': ' + id);
    entries.set(id, row);
  }
  return entries;
}

export function loadContent() {
  const manifest = read('manifest.json');
  const release = read('play/release.json');
  const sources = ['races', 'names', 'classes', 'backgrounds', 'traits/starting',
    'skills', 'proficiencies', 'equipment/packages', 'items'];
  if (manifest.schema_version !== 1 || manifest.content_version !== release.creation_version ||
      !Number.isInteger(release.version) || !Number.isInteger(release.creation_version) ||
      sources.length !== manifest.sources.length || !sources.every(s => manifest.sources.includes(s))) {
    throw Error('Unsupported creation manifest or mismatched play release');
  }

  const list = dir => index(files(dir).flatMap(file => {
    const rows = read(file);
    const single = ['races', 'backgrounds', 'traits/starting'].includes(dir);
    if (single === Array.isArray(rows)) throw Error('Unexpected definition shape in ' + file);
    return rows;
  }), dir);
  const classes = files('classes').map(dir => {
    const paths = files(dir);
    if (paths.length !== 2) throw Error('Unexpected class files in ' + dir);
    const c = read(dir + '/class.json');
    const pathsById = index(read(dir + '/specializations.json'), dir);
    return { ...c, pathsById };
  });
  const progression = read('play/progression.json');
  const creation = list('items');
  const goods = list('play/goods');
  const tonics = list('play/loot');
  for (const [id, item] of creation) {
    const good = required(goods.get(id), 'play good for ' + id);
    good.name = item.display_name;
    good.requires = item.required_proficiencies;
  }
  for (const [id, tonic] of tonics) {
    if (goods.has(id)) throw Error('Duplicate consumable ' + id);
    goods.set(id, { ...tonic, tonic: true, weight: 1 });
  }
  const gear = list('play/gear');
  const market = index(read('play/market.json').listings, 'listing', 'item');
  for (const id of [...gear.keys(), ...market.keys()]) required(goods.get(id), 'good ' + id);

  return {
    release, progression, director: read('play/director.json'), goods, gear, market,
    classes: index(classes, 'class'), schools: index(progression.schools, 'school'),
    disciplines: list('play/disciplines'), packages: list('equipment/packages'),
    races: list('races'), backgrounds: list('backgrounds'), traits: list('traits/starting'),
    skills: list('skills'), proficiencies: list('proficiencies'), field: read('play/field.json'),
    entities: list('play/entities'), incidents: list('play/incidents'),
    sites: list('play/sites'), settings: list('play/settings'),
    enemies: list('play/enemies'), families: list('play/families'), features: list('play/features'),
    treasures: list('play/treasures'), forge: read('play/forge.json'),
  };
}
