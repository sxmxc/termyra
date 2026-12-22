import { index, loadContent, required } from './content.mjs';
import { effect, rider, target, training } from './techniques.mjs';
import { equipmentPages } from './equipment.mjs';

const label = s => s[0].toUpperCase() + s.slice(1).replaceAll('_', ' ');
const path = (kind, id) => kind + '/' + String(id).replaceAll('_', '-');
const categories = {
  classes: 'Classes', specializations: 'Specializations', abilities: 'Abilities',
  races: 'Races', backgrounds: 'Backgrounds', traits: 'Starting traits',
  skills: 'Skills', proficiencies: 'Equipment proficiencies', equipment: 'Equipment',
  enemies: 'Enemies', families: 'Dungeon families',
};

export function reference() {
  const data = loadContent();
  const { progression } = data;
  required(progression.encounter, 'encounter XP');
  required(progression.discovery, 'discovery XP');
  const pages = new Map();
  const link = (to, title) => ({ to, title: required(title, 'title for ' + to) });
  const ref = (kind, id) => {
    const row = required((kind === 'equipment' ? data.goods : data[kind]).get(id), kind + '/' + id);
    return link(path(kind, id), row.display_name ?? row.name ?? row.title);
  };
  const refs = (kind, ids) => ids.map(id => ref(kind, id));
  const matching = (kind, test) => [...data[kind].values()].filter(test).map(x => ref(kind, x.id));

  function add(slug, title, description, rows, group = '', sections = []) {
    if (pages.has(slug) || !/^[a-z0-9/-]*$/.test(slug)) throw Error('Invalid or duplicate URL ' + slug);
    pages.set(slug, { slug, title: required(title, slug + ' title'), description, group,
      rows: rows.filter(([,v]) => !Array.isArray(v) || v.length), sections });
  }

  const tools = { add, ref, refs, link, path, matching };
  const starting = classPages(data, tools);
  originPages(data, tools);
  bestiary(data, tools);
  equipmentPages(data, tools);
  conditionPage(data, tools);
  add('advancement', 'Advancement', 'Earn ' + progression.encounter + ' XP for a victory and ' +
    progression.discovery + ' XP for a qualifying discovery. Completion XP by tier starts at tier zero. ' +
    'Active members receive full XP at settlement and reserves receive half rounded down. Reserves and new prospects stay within two earned levels of the player.', [
    ['Completion XP by tier', progression.completion], ['Attribute increases', progression.attributes],
    ['Path choice', link('specializations', 'Specializations at level ' + progression.path_levels[0])],
    ['Mastery', 'Choose one improvement per technique at levels ' + progression.mastery.join(', ') + '.'],
    ['Expert', progression.expert], ['Master', progression.master],
    ['Retrain with Ysra Dain', 'First time free for each member, then ' + progression.retraining_per_level + ' gold per level.'],
  ], '', [{ title: 'Cumulative experience', headers: ['Level', 'XP'],
    rows: progression.thresholds.map((xp, i) => [i + 1, xp]) }]);

  for (const [kind, title] of Object.entries(categories)) {
    const entries = [...pages.values()].filter(p => p.slug.startsWith(kind + '/'));
    if (kind === 'classes') {
      add(kind, title, '', [], '', [{
        title: 'Starting techniques', headers: ['Class', 'Menu', 'After rest', 'Techniques and costs'], rows: starting,
      }]);
      continue;
    }
    const groups = Map.groupBy(entries, p => p.group);
    const sections = [...groups].sort(([a],[b]) => a.localeCompare(b)).map(([group, list]) => ({
      title: group || 'All ' + title.toLowerCase(),
      links: list.sort((a,b) => a.title.localeCompare(b.title)).map(p => link(p.slug, p.title)),
    }));
    add(kind, title, ['enemies', 'families'].includes(kind) ? 'Spoilers ahead. These pages reveal encounters and hazards.' : '', [], '', sections);
  }
  const directory = ['rules', ...Object.keys(categories), 'conditions', 'forge', 'advancement'];
  const manual = new Map([['rules', 'Rules and rolls']]);
  add('', 'Game Reference', 'Enemy and dungeon pages include spoilers. This guide follows main. Older installations and previously issued adventures can use earlier rules.', [],
    '', [{ title: 'Browse by subject', links: directory.map(k => link(k, manual.get(k) ?? pages.get(k)?.title)) }]);
  for (const page of pages.values()) {
    const fields = [...page.rows, ...page.sections.flatMap(s => s.rows ?? s.links)].flat(2);
    if (!fields.length || page.sections.some(s => !(s.links ?? s.rows).length)) throw Error('Empty page ' + page.slug);
    for (const value of fields) {
      required(value, 'value on ' + page.slug);
      if (typeof value === 'object' && !pages.has(value.to) && !manual.has(value.to))
        throw Error('Broken reference from ' + page.slug + ' to ' + value.to);
    }
  }
  return { pages, release: data.release.version };
}

function conditionPage({ progression, field, goods, entities }, { add, ref }) {
  const rows = [
    ['Using force', 'Check the confirmation for injuries, lost points and exposure. Costs depend on the obstacle.'],
    ['Traps', 'A triggered trap calls for a save. Inspect the hazard to check what is at stake.'],
    ['Exhaustion', 'Escaping battle gives the active party −1 to skill checks until rest.'],
    ['Wounds', 'Rescue a fallen companion with H before victory or escape. Anyone still down rallies at 1 HP and takes a wound. Each wound subtracts 1 from saving throws, capped at −2. Death saves are separate.'],
    ['Hardcore', progression.fatal_wounds + ' untreated wounds kill a companion at settlement.'],
  ];
  for (const c of field.conditions) {
    rows.push([c.name, c.description + ' Attack rolls ' + (c.attack >= 0 ? '+' : '') + c.attack + ' until treated.'],
      ['Treatment for ' + c.name, [...goods.values()].filter(g => g.treats === c.id).map(g => ref('equipment', g.id))],
      ['Secure to cure ' + c.name, [...entities.values()].filter(h => h.treats === c.id).map(h => h.name)]);
  }
  add('conditions', 'Conditions and effects',
    'Type effects while exploring, press C in combat or select a condition on the character sheet and press Enter. Rest at the inn treats the whole roster, including reserves. One illness can persist after combat. A new illness replaces it. In battle, treatment uses the acting member’s quick action. Between fights choose a conscious deployed companion with Left/Right.', rows, '', [{
    title: 'Combat effects', headers: ['Effect', 'Consequence'],
    note: 'Guard, Ward and Counter expire at the recipient’s next turn after a foe acts. If no foe has acted, they survive one turn start and expire at the following one. Only a stronger grant renews this window. Combat effects clear after the encounter. A shorter regeneration cannot replace a longer one.',
    rows: [
      ['Root', 'Cancels the next Crush or Surface. Ordinary attacks still land.'],
      ['Mark', 'Adds 2 damage to the next hit.'],
      ['Expose', 'Reduces armor class by 2 for the next attack, even on a miss.'],
      ['Weaken', 'Disadvantage on the actor’s next attack across all its targets.'],
      ['Veil', 'Disadvantage on the next attack against the recipient.'],
      ['Curse', 'Adds 1 damage per hit for two target turns. Brand replaces the old curse.'],
      ['Slow', 'Moves the foe to the end of the next round.'],
      ['Armor', 'Adds the displayed defense until the foe acts.'],
      ['Guard', 'Attacks have disadvantage and heavy blows are blocked while active.'],
      ['Ward', 'Absorbs damage before HP until spent or expired.'],
      ['Counter', 'Returns 2 damage on the first hit survived.'],
      ['Burn', 'Sing inflicts Burn for ' + progression.burn_turns + ' main actions. Lose ' + progression.burn_hp + ' HP after each. Cleanse removes it.'],
      ['Regrowth', 'Restores ' + progression.regrowth_hp + ' HP at each affected turn start.'],
    ],
  }]);
}

function classPages(data, { add, ref, refs, link }) {
  const { classes, disciplines, schools, packages } = data;
  const starting = [];
  for (const id of [...disciplines.keys(), ...schools.keys()]) ref('classes', id);
  for (const c of classes.values()) {
    const id = c.id;
    const d = required(disciplines.get(id), id + ' discipline');
    const school = required(schools.get(id), id + ' progression');
    const paths = index(school.paths, id + ' specialization');
    const resource = d.resource === 'PactCharges' ? 'Pact charges' : required(d.resource, id + ' resource');
    const parent = ref('classes', id);
    const specialization = key => link(path(path('specializations', id), key),
      required(c.pathsById.get(key), id + ' path ' + key).display_name);
    // Choice::list reserves zero for the discipline signature. Other IDs are class-local.
    const abilities = [{ ...d, id: 0, name: d.ability, aim: 'One', quick: false, effect: 'None' }, ...d.skills];
    const ability = a => link(path(path('abilities', id), a.id === 0 ? 'signature' : 'skill-' + a.id), a.name);
    for (const a of abilities) {
      if (!Number.isInteger(a.id)) throw Error('Missing skill ID for ' + id);
      if (a.id === 0) required(a.damage, id + ' signature damage');
      if (a.path) required(a.unlock, a.name + ' unlock level');
      const level = a.unlock ?? 1;
      const action = ability(a);
      const rows = [
        ['Class', parent], ...(a.path ? [['Specialization', specialization(a.path)]] : []),
        ['Unlock', 'Level ' + level + (a.id === 0 ? ' · Signature' : '')],
        ['Action', required(a.quick, action.to + ' action') ? 'Quick' : 'Main'],
        ['Target', target(a)], ['Base cost', required(a.cost, action.to + ' cost') + ' ' + resource],
      ];
      if (a.damage) rows.push(['Base damage', a.damage + ' ' + required(a.element, action.to + ' damage type')]);
      if (a.healing) rows.push(['Healing', 'Up to ' + a.healing + ' HP']);
      if (a.mastery?.length) rows.push(['Mastery options', a.mastery.map(m => {
        if (m === 'Efficient') return 'Spend one less ' + resource;
        const [[kind, value]] = Object.entries(m);
        const prefix = { Pair: 'Two foes for ', Focus: 'One foe for ', Healing: 'Additional HP restored +',
          Control: 'Replace effect with ', Damage: 'Damage becomes ', Strength: 'Effect strength becomes ' };
        return required(prefix[kind], a.name + ' mastery') + value;
      })]);
      if (a.effect !== 'None') rows.push(['Effect', link('conditions', effect(a, data.progression))]);
      if (a.rider && !(a.rider.Quarry && !a.damage)) rows.push(['Path benefit', rider(a)]);
      rows.push(['See also', link('rules', 'Attacks, defenses and healing')]);
      add(action.to, action.title, 'Base values before training, equipment and combat effects.', rows, parent.title);
    }
    for (const key of c.specializations) {
      const p = required(paths.get(key), id + ' progression for ' + key);
      const spec = specialization(key);
      const actions = abilities.filter(a => a.path === key);
      if (!actions.length) throw Error('Missing path actions for ' + spec.to);
      const [first, second, choice, cap] = data.progression.path_levels;
      add(spec.to, spec.title, p.description, [
        ['Class', parent], ['+2 at levels ' + first + ' and ' + choice, ref('skills', p.skill)],
        ['Level ' + first, training[p.first]], ['Level ' + second, training[p.late]],
        ['Level ' + choice, p.directions.map(k => training[k]).join(' or ')],
        ['Capstone at ' + cap, p.capstone.map(k => training[k]).join(' and ')],
        ...actions.map(a => ['Level ' + a.unlock, ability(a)]),
      ], parent.title);
    }
    const initial = ['Rage', 'Conviction'].includes(d.resource) ? 0 : d.capacity;
    starting.push([parent, d.menu, initial + '/' + d.capacity + ' ' + resource,
      abilities.filter(a => !a.unlock || a.unlock === 1).map(a => link(ability(a).to,
        a.name + ' (' + (a.cost || 'free') + (a.quick ? ' quick' : '') + ')'))]);
    const preset = c.recommended_attributes;
    const classActions = abilities.filter(a => !a.path);
    add(parent.to, parent.title, required(c.description, id + ' description'), [
      ['Primary attribute', label(d.attribute)], ['Hit die', d.hit_die.toLowerCase()],
      ...(d.recovery ? [['Recovery', d.recovery + ' ' + resource + (['Rage','Conviction'].includes(d.resource) ? ' after a free main attack or Defend' : ' after a main action')]] : []),
      ['Saving throws', d.saves.map(label)], ['Resource capacity', required(d.capacity, id + ' capacity') + ' ' + resource],
      ['Trained skills', refs('skills', c.trained_skills)], ['Choose one', refs('skills', c.skill_options)],
      ['Proficiencies', refs('proficiencies', c.equipment_proficiencies)],
      ['Starting techniques', classActions.filter(a => !a.unlock || a.unlock === 1).map(ability)],
      ...classActions.filter(a => a.unlock > 1).map(a => ['Level ' + a.unlock, ability(a)]),
      ...d.growth.map(([level, amount]) => ['Level ' + level, '+' + amount + ' maximum ' + resource]),
      ['Paths at level ' + data.progression.path_levels[0], c.specializations.map(specialization)],
      ['Training at ' + data.progression.training_levels.join(', '), training[school.feature]],
      ['Recommended background', ref('backgrounds', c.recommended_background)],
      ['Purchased scores', Object.entries(preset.purchased).map(([k,v]) => label(k) + ' ' + v)],
      ['Bonuses', label(preset.plus_two) + ' +2, ' + label(preset.plus_one) + ' +1'],
      ...c.starting_packages.map(key => {
        const kit = required(packages.get(key), 'kit ' + key);
        return [kit.display_name, refs('equipment', kit.items)];
      }),
    ]);
  }

  return starting.sort(([a], [b]) => a.title.localeCompare(b.title));
}

function originPages(data, { add, ref, refs, matching, link }) {
  const { races, backgrounds, traits, skills, proficiencies, field, goods, features } = data;
  for (const r of races.values()) {
    const rule = required(field.races[r.id], 'field rule ' + r.id);
    add(path('races', r.id), r.display_name, required(r.description, r.id + ' description'), [
      ['Training', refs('skills', r.trained_skills)],
      ['Open skill picks', r.additional_trained_skill_choices],
      ['Field specialty (+2)', refs('skills', rule.skills)],
      ...(rule.luck ? [['Luck', 'Reroll the party’s first failed field check once per expedition.']] : []),
      ['Lore', r.lore],
    ]);
  }
  for (const b of backgrounds.values()) {
    add(path('backgrounds', b.id), b.display_name, b.description, [
      ['Training', refs('skills', b.trained_skills)],
      ['Field specialty (+2)', refs('skills', field.backgrounds[b.id])],
      ['Possessions', refs('equipment', b.starting_possessions)],
      ['Knowledge', b.starting_knowledge], ['Lore', b.lore], ['Story hook', b.adventure_hook],
    ]);
  }
  for (const t of traits.values()) {
    required(field.traits[t.id], 'active trait ' + t.id);
    add(path('traits', t.id), t.display_name, 'Choose up to two compatible traits at creation.', [
      ['Benefit', t.pending_benefit], ['Drawback', t.pending_drawback],
      ['Incompatible', matching('traits', other => t.conflicts.includes(other.id) || other.conflicts.includes(t.id))],
    ]);
    refs('traits', t.conflicts);
  }
  for (const s of skills.values()) {
    const trained = x => x.trained_skills.includes(s.id);
    add(path('skills', s.id), s.display_name, '', [
      ['Attribute', label(s.attribute)], ['Class training', matching('classes', trained)],
      ['Class option', matching('classes', c => c.skill_options.includes(s.id))],
      ['Background training', matching('backgrounds', trained)], ['Race training', matching('races', trained)],
      ['Race specialty', matching('races', r => field.races[r.id].skills.includes(s.id))],
      ['Background specialty', matching('backgrounds', b => field.backgrounds[b.id].includes(s.id))],
      ['Field techniques', [...new Set([...features.values()]
        .filter(o => o.technique?.skill === s.id).map(o => o.technique.verb))]],
      ['Equipment', [...goods.values()].filter(g => g.skill === s.id).map(g => ref('equipment', g.id))],
      ['Resolution', link('rules', 'Checks and training')],
    ]);
  }
  for (const p of proficiencies.values()) {
    add(path('proficiencies', p.id), p.display_name, 'You need all proficiencies listed on an item to equip it.', [
      ['Classes', matching('classes', c => c.equipment_proficiencies.includes(p.id))],
      ['Equipment', [...goods.values()].filter(g => g.requires?.includes(p.id)).map(g => ref('equipment', g.id))],
    ]);
  }
}

function bestiary(data, { add, ref, refs, matching }) {
  const { families, enemies, incidents, entities, settings, sites } = data;
  const growth = data.progression.difficulty;
  const ranks = ['Minion', 'Standard', 'Elite', 'Keeper'];
  for (const f of families.values()) {
    required(data.treasures.get(f.id), 'treasure table for ' + f.id);
    const population = [...settings.values()].filter(s => s.families.includes(f.id));
    const events = [...incidents.values()].filter(i => i.families.includes(f.id));
    const groups = [...population.flatMap(s => s.sites), ...events.flatMap(i => i.add ?? [])];
    const hazards = new Set(groups.flatMap(id => required(sites.get(id), id).members)
      .flatMap(m => m.choose).filter(id => required(entities.get(id), id).disarm));
    add(path('families', f.id), f.title, '', [
      ['Possible names', f.names], ['Inhabitants', refs('enemies', f.inhabitants)],
      ['Keeper', ref('enemies', f.boss)],
      ['Trap saves', f.exploration.traps.map(({ name, save, consequence }) => {
        const effect = typeof consequence === 'string' ? consequence :
          consequence.Condition ? required(data.field.conditions.find(c => c.id === consequence.Condition), name).name : consequence.Damage ? 'lose ' + consequence.Damage + ' HP' : 'lose up to ' + consequence.Drain + ' class points';
        return name + ' · ' + label(save) + ' DC 10 · on failure, ' + effect;
      })],
      ['Field hazards', [...hazards].map(id => label(entities.get(id).name))],
    ]);
  }
  for (const e of enemies.values()) {
    const keeper = matching('families', f => f.boss === e.id);
    const native = matching('families', f => f.inhabitants.includes(e.id) ||
      [f.boss, ...f.inhabitants].some(key => {
        const host = enemies.get(key);
        return host.allies.includes(e.id) || host.summon === e.id;
      }));
    const escorts = matching('enemies', x => x.allies.includes(e.id));
    refs('enemies', e.allies);
    const hp = required(growth.hp_tenths[ranks.indexOf(e.rank)], e.rank) / 10;
    add(path('enemies', e.id), e.name, 'Growth counts levels above first. Round gains down. Company size and levels also affect Keeper HP.', [
      ['Natural levels', e.levels.join('–')], ['Rank', e.rank], ['Role', e.role],
      ['HP per level', hp], ['Base attack', e.attack], ['Dexterity', e.dexterity],
      ['Levels per +1 attack', growth.attack_levels], ['Levels per +1 damage', growth.damage_levels],
      ['Levels per +1 armor class', growth.armor_levels],
      ...(e.variant ? [['Possible variant from level 5', e.variant === 'Armored'
        ? 'Armored (+' + data.director.armored + ' armor class)' : 'Frenzied (+' + data.director.frenzy + ' strike damage at ' + data.director.frenzy_percent + '% HP or below)']] : []),
      ['Keeper of', keeper], ['Found in', native],
      ['Can accompany', escorts], ['Called by', matching('enemies', x => x.summon === e.id)],
      ['Base HP', e.hp], ['Base armor class', e.ac], ['Base damage', e.damage],
      ['Reach', e.reach === 'Any' ? 'Either rank' : 'Front rank first'],
      ...(e.pattern.includes('Mend') ? [['Mend', (e.mend ?? data.director.mend) + ' HP, up to ' + data.director.mend_limit + ' uses']] : []),
      ...(e.pattern.includes('Cover') ? [['Cover', '+' + data.director.cover + ' armor class']] : []),
      ['Known actions', [...new Set(e.pattern)].sort()],
      ...(e.summon ? [['Can call', ref('enemies', e.summon)]] : []),
    ], keeper.length ? 'Keepers' : 'Inhabitants and reinforcements');
  }
}
