import {
  createReadStream,
  readFileSync,
  writeFileSync,
  appendFileSync,
} from "node:fs";
import { createInterface } from "node:readline";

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
      "repeatRecovery",
      board.filter((v) => v.spec.quest?.goal === "Recover").length > 1,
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
      board.push(r);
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
      if (s.quest) labels.push(s.quest.goal + "/" + s.threat);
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
        for (const k of ["goal", "incident", "setting"]) count(k, s.quest[k]);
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
          const { source, reference, owner, subject, key, knows } = o.state;
          const at = (i) => room.objects[i];
          links.push(
            [
              o.id,
              at(source)?.id,
              at(reference)?.id,
              owner,
              at(subject)?.id,
              knows,
            ].join("/"),
          );
          if (s.quest?.targets.includes(key)) {
            const gate = at(source);
            targets.push(
              gate
                ? gate.locked
                  ? "lock"
                  : gate.state?.cleared != null
                    ? "obstacle"
                    : "custodian"
                : reference != null
                  ? "document"
                  : "direct",
            );
          }
        }
      count("relations", links.sort().join("+"));
      count(
        "structure",
        [
          s.quest?.goal ?? "Independent",
          ...targets.sort(),
          ...(!targets.length ? [r.alternative] : []),
        ].join("/"),
      );
    } else if (r.steps) {
      const route = r.strategy;
      accumulate(route+" tier "+board.at(-1).spec.threat,{completed:+(r.status==="completed"),defeat:+(r.status==="defeat")});
      count(route + "Outcome", r.status);
      const sequence = r.steps
        .filter((t) => t.command.Interact && !t.error)
        .map((t) => t.command.Interact[1])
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
            differentCommands: sequence !== skill,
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
      if (r.next && route === "contract" && board.at(-1)?.spec.quest)
        count(
          "recentRepeat",
          r.next.some((e) => e.spec.quest?.incident === board.at(-1).spec.quest.incident),
        );
      accumulate(route, {
        completed: +(r.status === "completed"),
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
      const contact = r.keeper ? "keeper" : "patrol";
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
