// These meanings live in engine/src/encounter/{actions,party,techniques}.rs.
// Costs and dice remain authored values. Never simulate an attack here.
import { required } from './content.mjs';

export const training = {
  Strike: 'Strike (+1 weapon power)', Spell: 'Spell (+1 ability power)',
  Vitality: 'Vitality (+4 maximum HP)', Guard: 'Guard (+1 armor class)',
};

export function target(a) {
  if (a.aim === 'SelfOnly') {
    return ['Ward', 'Regrowth', 'Sanctuary', 'Cleanse'].includes(a.effect) ? 'Self or ally' : 'Self';
  }
  return required({ One: 'One foe', Pair: 'Two living foes required', All: 'All foes' }[a.aim], 'target for ' + a.name);
}

const effects = {
  Cleanse: 'Remove Burn',
  Entangle: 'Root and Weaken',
  Leech: 'On hit, recover 3 HP or 5 against a cursed foe',
  Interrupt: 'Cancel a channel on hit',
};

export function effect(a, progression) {
  if (a.effect === 'Regrowth') return 'Heal ' + progression.regrowth_hp + ' HP for ' + a.strength + ' turns';
  if (a.strength) return 'Ward ' + a.strength + (a.effect === 'Iron' ? ' and Counter' : '');
  return effects[a.effect] ?? required(a.effect, 'effect for ' + a.name);
}

const riders = {
  Ambush: 'damage in round one or against a foe at half HP or less.',
  Attune: 'damage against elemental weakness before the weakness bonus.',
  Bind: 'Curse surviving targets on hit.',
  Chorus: 'Grant the party two turns of Regrowth.',
  Decoy: 'Veil the party.',
  Dread: 'Slow surviving targets on hit.',
  Feint: 'Veil yourself.',
  Fury: 'damage at half HP or less.',
  Hound: 'Mark surviving targets on hit.',
  Parry: 'Counter the next hit for 2.',
  Pilfer: 'Recover one resource point on interrupt against a surviving foe.',
  Quarry: 'damage against marked foes. Mark surviving targets on hit.',
  Reap: 'damage against foes at half HP or less.',
  Remnants: 'damage after a foe falls in this encounter.',
  Sacrifice: 'Spend up to 3 HP, leaving at least 1.',
  Sentence: 'Mark surviving targets on hit.',
  Snipe: 'damage from behind a living front rank.',
  Storm: 'damage against slowed foes.',
  Study: 'Reveal elemental weakness before rolling.',
};

export function rider(a) {
  if (typeof a.rider === 'object') {
    const [[kind, bonus]] = Object.entries(a.rider);
    if (kind === 'Aegis') return 'Ward the party for ' + bonus + ', doubled at the capstone.';
    return '+' + bonus + ' ' + required(riders[kind], a.name);
  }
  switch (a.rider) {
    case 'Bulwark': return 'Guard yourself and ward the party for ' + (a.damage ? 6 : 3) + '.';
    case 'Shift': return a.damage ? 'Counter the next hit.' : 'Guard yourself.';
    case 'Cadence': return a.damage ? 'Add positive weapon power to damage.' : 'Guard yourself.';
    default: return required(riders[a.rider], 'technique explanation for ' + a.name);
  }
}
