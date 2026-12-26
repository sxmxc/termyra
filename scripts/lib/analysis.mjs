import {
  createReadStream,
  readFileSync,
  writeFileSync,
  appendFileSync,
} from "node:fs";
import { createInterface } from "node:readline";

// Count a decision only where competing approaches have different costs,
// risks or consequences. Inspecting an object, aliases and ordering do not count.
function tradeoff(actions) {
  const has = (...verbs) => verbs.some((v) => actions.includes(v));
  return (has("force") && has("pick", "disarm", "move", "unlock"))
    || (has("threaten") && has("persuade", "present"))
    || (has("present") && has("persuade"))
    || (has("unlock") && has("pick"))
    || (has("disarm") && has("open", "move"));
}

export async function summarize(dir) {
  const stages = JSON.parse(readFileSync(dir + "/aggregate.json", "utf8"));
  const counts = Object.create(null),
    groups = Object.create(null);
  function count(field, key) {
    const table = (counts[field] ??= Object.create(null));
    table[key] = (table[key] ?? 0) + 1;
  }
  function accumulate(key, values) {
    const group = (groups[key] ??= { samples: 0 });
    group.samples++;
    for (const [k, v] of Object.entries(values))
      if (Number.isFinite(v)) group[k] = (group[k] ?? 0) + v;
  }
  const kind = (c) => typeof c === "string" ? c : Object.keys(c)[0];
  const shape = (q) => q
    ? [q.all.map(kind).sort().join("+"), q.any.map(kind).sort().join("|")].join("/")
    : "independent";
  const approaches = (sequence) => sequence.split(" ")
    .filter(v => v && v !== "examine")
    .map(v => ({ free: "move", help: "calm", secure: "disarm" })[v] ?? v)
    .sort().join(" ");
  let current;
  let board = [],
    previous,
    contract,
    skill;
  function flush() {
    if (!board.length) return;
    const repeated = (fn) => new Set(board.map(fn)).size < board.length;
    count(
      "duplicateTask",
      repeated((v) => v.task),
    );
    count(
      "duplicateBrief",
      repeated((v) => v.brief),
    );
    count(
      "duplicatePair",
      repeated((v) => JSON.stringify([v.task, v.brief])),
    );
    count(
      "repeatedConditions",
      repeated((v) => shape(v.spec.quest)),
    );
    board = [];
  }
  for await (const line of createInterface({
    input: createReadStream(dir + "/records.jsonl"),
  })) {
    const r = JSON.parse(line),
      s = r.spec;
    count("status", r.status);
    if (r.rooms) {
      if (previous !== r.seed) flush();
      previous = r.seed;
      current = r;
      if (s.quest) board.push(r);
      count("entry", r.entry);
      accumulate(r.entry + " " + s.family, {quiet: +r.quiet, sites: s.sites.length});
      count(r.entry + " sites", s.sites.length);
      for (const id of s.sites) count(r.entry + " coverage", id);
      const { subjects, patrols, kinds, roles } = r.layout;
      const forms = patrols.map((p) => JSON.stringify(p.ids));
      const frequencies = forms.map((f) => forms.filter((x) => x === f).length);
      const layout = {
        repeated: +(new Set(forms).size < forms.length),
        adjacent: +forms.some((f, i) => forms[i - 1] === f),
        maxFrequency: Math.max(0, ...frequencies),
        kinds,
        roles,
      };
      count("peakFormation", layout.maxFrequency);
      const labels = ["all", s.family, "tier " + s.threat, s.family + "/" + s.threat];
      for (const label of labels) accumulate("layout " + label, layout);
      if (s.quest) labels.push(shape(s.quest) + "/" + s.threat);
      const far = subjects.sort((a, b) => b.distance - a.distance)[0];
      for (const label of labels) {
        if (far)
          accumulate("subject " + label, {
            distance: far.distance,
            immediate: +(far.distance <= 1),
            exposure: far.exposure,
            restricted: +subjects.some((target) => target.restricted),
          });
        patrols.forEach(({ budget, spent, elite, fixed }, i) => {
          const repeated = forms.indexOf(forms[i]) < i;
          accumulate("patrol " + label, {
            budget, spent, elite: +elite,
            repeat: +repeated,
            fixedRepeat: +(fixed && repeated),
          });
        });
      }
      for (const k of ["family", "threat", "level"]) count(k, s[k]);
      if (s.quest)
        count("conditions", shape(s.quest));
      count("size", r.size);
      count("founderLevel", r.level);
      count("company", r.party.map(([name]) => name).join("+"));
      count(
        "foldedPrefix",
        r.rooms.slice(0, 5).every(({ at }, i) => at[0] === i && at[1] === 0),
      );
      const objects = r.rooms.flatMap((room) =>
        room.objects.filter((o) => o.state),
      );
      count(
        "assistance",
        objects.some((o) => o.state.helped != null),
      );
      count(
        "danger",
        objects.some((o) => o.state.disabled != null),
      );
      count(
        "population",
        objects
          .map((o) => o.id)
          .sort()
          .join("+"),
      );
      const links = [],
        targets = [];
      for (const room of r.rooms)
        for (const o of room.objects) {
          if (!o.state) continue;
          const { source, support, owner, subject, key, knows } = o.state;
          const at = (i) => room.objects[i];
          const linksHere = [
            source != null && (at(source)?.locked ? "lock" : at(source)?.state?.cleared != null ? "move" : "social"),
            support && kind(support),
            owner && "owned",
            subject != null && "aid",
            knows && "informs",
            o.state.disabled != null && "hazard",
            o.state.helped != null && "care",
            o.state.proven != null && "study",
            o.state.disposition != null && "disposition",
          ].filter(Boolean);
          links.push(linksHere.sort().join("+") || "unlinked");
          if (s.quest && [...s.quest.all, ...s.quest.any].some(c => typeof c === "object" && Object.values(c)[0] === key)) {
            const gate = at(source);
            targets.push(
              gate
                ? gate.locked
                  ? "lock"
                  : gate.state?.cleared != null
                    ? "obstacle"
                    : "custodian"
                : support != null
                  ? kind(support)
                  : "direct",
            );
          }
        }
      count(r.entry + " relations", links.sort().join("+"));
      count(
        "structure",
        [
          shape(s.quest),
          ...targets.sort(),
          ...links.sort(),
        ].join("/"),
      );
    } else if (r.steps) {
      const route = r.strategy;
      const choices = r.steps.filter(t => t.actions);
      const band = current.level < 7 ? "early" : current.level < 14 ? "middle" : "late";
      const party = current.size === 1 ? "solo" : "company";
      accumulate([r.entry, current.spec.family, band, party, route].join("/"), {
        ...r.metrics, choices: choices.filter(t => tradeoff(t.actions)).length,
        interactions: choices.length, failed: r.failed_checks,
        finished: +["completed", "returned"].includes(r.status),
      });
      accumulate(route + " tier " + current.spec.threat, {
        finished: +["completed", "returned"].includes(r.status),
        defeat: +(r.status === "defeat"),
      });
      count(route + "Outcome", r.status);
      count("tradeoffs", choices.filter(t => tradeoff(t.actions)).length);
      const sequence = r.steps
        .filter((t) => (t.command.Interact || t.command === "Parley") && !t.error)
        .map((t) => t.command.Interact?.[1] ?? t.command)
        .join(" ");
      count(route + "Sequence", sequence + " / " + r.status);
      for (const item of r.equipment ?? []) {
        count(route + "Quality", item.quality);
        if (r.metrics.retained) {
          count(route + "RetainedQuality", item.quality);
          for (const [kind] of item.effects)
            count(route + "RetainedEffect", kind);
        }
        for (const [kind] of item.effects) count(route + "Effect", kind);
      }
      if (route === "contract") {
        contract = r;
        skill = sequence;
      }
      if (
        contract?.seed === r.seed &&
        contract.id === r.id &&
        route === "force"
      ) {
        const cost = (v) => [
          v.final_hp,
          v.final_points,
          v.metrics.supplies,
          v.metrics.wounds,
          v.metrics.gold,
          v.metrics.xp,
        ];
        count(
          "alternatives",
          JSON.stringify({
            differentActions: approaches(sequence) !== approaches(skill),
            differentCostOrReward: String(cost(contract)) !== String(cost(r)),
            differentOutcome: contract.status !== r.status,
          }),
        );
      }
      if (
        route === "explore" &&
        contract?.status === "completed" &&
        contract.seed === r.seed &&
        contract.id === r.id
      ) {
        count("continuedOutcome", r.status);
        if (["completed", "defeat"].includes(r.status)) {
          const diff = {};
          for (const k of Object.keys(contract.metrics))
            diff[k] = r.metrics[k] - contract.metrics[k];
          accumulate("continueMinusExtract", diff);
        }
      }
      if (r.next && route === "contract" && current?.spec.quest)
        count(
          "recentRepeat",
          r.next.some((e) => e.spec.quest?.id === current.spec.quest.id),
        );
      accumulate(route, {
        finished: +["completed", "returned"].includes(r.status),
        failed: r.failed_checks,
        hp: r.final_hp,
        points: r.final_points,
        ...r.metrics,
      });
    } else if (r.stats) {
      const strategy = r.strategy;
      const metrics = {
        wins: +(r.status === "win"),
        losses: +(r.status === "defeat"),
        timeouts: +(r.status === "timeout"),
        ...r.stats,
        incoming: r.stats.damage[1],
        healed: r.stats.healing[1],
      };
      if (r.level === 20) {
        const variant = r.alternate ? "alternate" : "default";
        accumulate(strategy + " mastery " + variant, metrics);
        const opener = r.decisions[0]?.Decide?.skill;
        if (opener && r.size === 1) count(strategy + " solo opening " + variant,
          r.build.class + " " + JSON.stringify(opener));
      }
      if (r.paired) continue;
      const profile = r.profile;
      const contact = r.elite ? "elite" : "population";
      accumulate([strategy, profile, r.build.class].join("/"), metrics);

      for (const label of [
        "all",
        r.build.class,
        "level " + r.level,
        "path " + (r.party[0][2] ?? "none"),
        [1, 10, 20].includes(r.level) ? "matched levels" : "intermediate levels",
        "party " + r.size,
        contact,
        "threat " + s.threat,
        "foes " + r.start.foes.length,
        profile,
        [r.build.class, r.level, r.size, contact, profile].join("/"),
      ])
        accumulate(strategy + " " + label, metrics);
    }
  }
  flush();
  const lines = ["", "## Distributions and per-run means", ""];
  for (const [k, table] of Object.entries(counts)) {
    const top = Object.entries(table).sort((a, b) => b[1] - a[1]);
    lines.push(
      "- " +
        k +
        " (" +
        top.length +
        ") " +
        top
          .slice(0, 8)
          .map(([name, n]) => name + " × " + n)
          .join(", "),
    );
  }
  for (const [k, { samples, ...totals }] of Object.entries(groups)) {
    if (k.includes("/")) continue;
    lines.push(
      "- " +
        k +
        " (" +
        samples +
        ") " +
        Object.entries(totals)
          .map(([name, n]) => name + " " + (n / samples).toFixed(2))
          .join(", "),
    );
  }
  writeFileSync(
    dir + "/aggregate.json",
    JSON.stringify({ stages, counts, groups }, null, 2),
  );
  appendFileSync(dir + "/summary.md", lines.join("\n") + "\n");
}
