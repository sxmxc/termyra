import { required } from './content.mjs';

const slot = key => ({ Main: 'Main hand', Off: 'Off hand' }[key] ?? key);
const signed = n => n > 0 ? '+' + n : String(n);

function category(item, gear, stock) {
  if (item.tonic) return 'Consumables';
  if (gear?.Weapon) return 'Weapons';
  if (gear?.Shield) return 'Shields';
  if (gear) return 'Armor';
  if (item.slot === 'Back' && item.requires?.length) return 'Implements';
  if (item.slot) return 'Accessories';
  if (item.skill) return 'Tools';
  return stock === 'Valuable' ? 'Valuables' : 'Personal possessions';
}

export function equipmentPages(data, { add, ref, refs, link, path }) {
  const { goods, gear, market, forge, treasures } = data;
  const bases = new Set();
  for (const t of treasures.values()) {
    ref('families', t.id);
    for (const key of [...t.common, ...t.uncommon, ...t.rare, ...(t.advanced ?? [])]) {
      if (required(goods.get(key), 'treasure ' + key).slot) bases.add(key);
    }
  }

  for (const g of goods.values()) {
    const entry = gear.get(g.id);
    const effect = entry?.effect;
    const listing = market.get(g.id);
    const group = category(g, effect, listing?.stock);
    if (['Main', 'Body', 'Off'].includes(g.slot)) required(effect, g.id + ' gear effect');
    const rows = [['Category', group], ['Weight', g.weight]];
    if (g.slot) rows.push(['Slot', slot(g.slot) + (g.two ? ' · Two hands' : '')]);
    if (g.quality) rows.push(['Base quality', g.quality]);
    if (g.requires?.length) rows.push(['Requires', refs('proficiencies', g.requires)]);
    if (effect?.Weapon) {
      const w = effect.Weapon;
      rows.push(['Weapon', w.style], ['Base damage', w.die.toLowerCase() + ' ' + required(entry.element, g.id + ' element')]);
    } else if (effect) {
      const [[kind, amount]] = Object.entries(effect);
      rows.push(['Defense', kind === 'Shield' ? '+' + amount + ' AC' : kind + ' armor · base AC ' + amount]);
    }
    for (const [key, label] of [['power', 'Weapon power'], ['magic', 'Magic'], ['defense', 'Armor class']]) {
      if (g[key]) rows.push([label, signed(g[key])]);
    }
    if (g.skill) rows.push([g.slot ? '+1 while equipped' : '+1 while carried', ref('skills', g.skill)]);
    if (g.bane?.length) rows.push(['+' + forge.bane_damage + ' weapon damage against', refs('enemies', g.bane)]);
    if (g.tonic) {
      if (g.healing) rows.push(['Healing', 'Up to ' + required(g.healing, g.id + ' healing') + ' HP']);
      if (g.restore) rows.push(['Resource recovery', g.restore]);
      if (g.treats) rows.push(['Treatment', link('conditions', 'Cures ' + required(data.field.conditions.find(c => c.id === g.treats), g.id).name + ' even at full HP')]);
    }
    if (listing?.stock === 'Valuable') {
      rows.push(['Trade', 'Sell to the merchant. Unavailable for purchase.']);
    } else if (listing) {
      rows.push(['Base shop price', required(listing.price, g.id + ' price') + ' gold']);
      if (listing.stock === 'Special') rows.push(['Stock', 'Limited. A referral can reduce the price.']);
    }
    if (listing?.resale) rows.push(['Base resale', listing.resale + ' gold before generated bonuses']);
    if (bases.has(g.id)) rows.push(['Generated variants', link('forge', 'Materials and modifiers')]);
    add(path('equipment', g.id), g.name, g.tonic ? 'The drinker spends a quick action in combat.' :
      required(g.description, g.id + ' description'), rows, group);
  }

  function bonus(value, unique = false) {
    if (value.Skill) {
      const skill = ref('skills', value.Skill);
      return link(skill.to, (unique ? '+2 ' : '+1 or +2 ') + skill.title);
    }
    if (value.Hunt) {
      const foe = ref('enemies', value.Hunt);
      return link(foe.to, '+' + forge.bane_damage + ' weapon damage against ' + foe.title);
    }
    if (value.Class || value.Path) {
      const [wearer, kind, strength] = value.Class ?? value.Path;
      return (value.Class ? 'Class ' : 'Path ') + wearer.replaceAll('_', ' ') + ' · ' + bonus({ On: [kind, strength] });
    }
    if (value.On) {
      const [kind, strength] = value.On;
      return required({
        BreakMark: 'Single-target hit consuming Mark adds ' + strength + ' damage',
        Brace: 'Defend grants the wearer Ward ' + strength,
        Rescue: 'Healing another ally grants them Ward ' + strength,
        Disrupt: 'Single-target interrupt restores ' + strength + ' class point to the wearer',
      }[kind], 'conditional effect ' + kind);
    }
    const n = forge.modifier_strength;
    return required({ Edge: '+' + n + ' weapon power', Spell: '+' + n + ' magic', Guard: '+' + n + ' AC',
      Frail: '−' + n + ' AC', Heavy: '−' + n + ' magic' }[value], 'modifier ' + value);
  }

  add('forge', 'Generated equipment',
    'A family supplies the base. Material adjusts weight (minimum one) and resale value. Inspect the item to see every property. The short name shows only one modifier. Comparisons show the change for the selected wearer. A rolled item keeps its identity through extraction, loans, storage, sale and buyback.',
    [], '', [
      { title: 'Rarity', headers: ['Quality', 'Rolled modifiers'],
        rows: ['Common', 'Uncommon', 'Rare', 'Epic', 'Legendary'].map((name, i) => [name, i]),
        note: 'Legendary gear also carries the keeper’s bane if missing. Unique pieces have their own combinations.' },
      { title: 'Equipment bases', links: refs('equipment', [...bases].sort()) },
      { title: 'Materials', headers: ['Material', 'Weight', 'Value bonus', 'Compatible bases'],
        rows: forge.materials.map(m => {
          refs('families', m.families);
          return [m.name, signed(required(m.weight, m.name + ' weight')), m.value, refs('equipment', m.bases)];
        }) },
      { title: 'Modifiers', headers: ['Name', 'Slots', 'Eligible bases', 'Benefit'],
        note: 'Only the strongest generated bonus per skill applies. Generated weapon, magic and armor bonuses each cap at +' + forge.modifier_strength + ' over base. Repeated banes count once per enemy. Conditional effects start at Rare. Class and path restrictions affect only that bonus. You can still equip a suitable base. Only the strongest of each type applies, once per action. Penalties add together.',
        rows: forge.modifiers.map(m => [m.name, m.slots.map(slot), m.bases ? refs('equipment', m.bases) : 'Any in slot', bonus(m.effect)]) },
      { title: 'Unique equipment', headers: ['Name', 'Base', 'Family', 'Properties'],
        rows: forge.relics.map(r => [r.name, ref('equipment', r.base), ref('families', r.family),
          r.effects.map(e => bonus(e, true))]) },
    ]);
}
