# Balance and evaluation

Use [rules and rolls](../src/content/docs/reference/rules.md) for player calculations, [difficulty and progression](../src/content/docs/playing/rules.md) for scaling and [the Director guide](../src/content/docs/authoring/dungeon-master.md) for assignment construction. The values below explain tuning and evaluation assumptions. Production definitions and engine calculations govern play.

## Advancement

The [progression policy](../../content/play/progression.json) separates earned experience from applied choices. When comparing party strength, record both. The catch-up floor is the threshold two earned levels behind the founder. At 3,885 founder XP, a recruit starts with at least 3,220 XP but can still be waiting on early choices.

For the proficiency baseline, enumerate the twenty natural rolls equally with a neutral attribute modifier and +6 proficiency. Exclude assistance, equipment, path, origin and condition modifiers. These historical samples weight checks equally rather than by actual frequency in play.

| Sample | Trained | Expert | Master |
| --- | ---: | ---: | ---: |
| 17 entity checks | 73.8% | 88.8% | 99.7% |
| 10 feature difficulties | 72.5% | 87.5% | 95% |
| Dialogue DC 14 | 65% | 80% | 95% |

## Class techniques

Use the generated [class tables](https://sxmxc.github.io/termyra/reference/classes/) and [specializations](https://sxmxc.github.io/termyra/reference/specializations/) for costs, grants, growth and effects. The controlled comparisons cover 135 path improvements and both advanced directions. They measure what selected builds can do. They cannot establish how easily players discover the options.

Keep single-target openings and all-foe damage separate when evaluating class performance. A qualifying single-target hit adds two before affinity. An all-foe attack halves positive flat ability power for damage only. Include the number of legal targets and resources recovered during the encounter.

## Equipment and item generation

The [forge](../../content/play/forge.json) uses separate draws for base and properties. Elite leads and key-protected or lower-floor caches improve the base draw. From Deadly, half the rare draws in families with advanced loot use that pool. A rare base does not ensure a rare result.

The property score starts at 0–99, adds five per threat step above Low, then adds 6 for a patrol, 12 for assignment, 26 for cache or 48 for an elite-led group. Thresholds 35, 85, 112 and 130 give one through four properties. A matching unique can take priority at 90 on an elite victory, cache or assignment. Compare both quality and the number of properties that actually trigger for the wearer.

Consignments try up to twelve patrol-quality draws per route and skip plain pieces and effects inactive for the founder. Eligibility to equip still matters. The price adds twelve times the square of the effect count to the base price, with a floor one gold above resale. The controlled elite route sells unworn surplus, prioritizes three hires and five upgrades and can spend another 1,060 gold equipping companions at the cap. It holds the objective constant and rests freely. Compare against routes that retain finds or buy emergency supplies before drawing conclusions about demand.

## Contracts and settlement

The [assignment rules](../src/content/docs/playing/dungeon-master.md) distinguish public terms from optional actions. Count a personal commission on successful extraction. A surviving company can retain the promise after an unsuccessful trip. For eligible completed returns, the [Director policy](../../content/play/director.json) sets an 85% referral chance. Distinguish eligible returns from all completions.

Compare contract level, threat, deployed strength and route together. Each enemy defines its own HP growth in tenths per level above first. Round down after multiplication. Attack and damage increase every two levels and armor every four. Enemies with a `company_divisor` gain additional HP equal to adjusted HP times the deployed percentage points above 100 divided by that value, rounded down. Separate company comparisons from consecutive solo expeditions and distinguish the initial offer from subsequent boards.
