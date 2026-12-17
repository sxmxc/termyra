# Authoring character creation

Edit [creation-v1.json](creation-v1.json) and run `cargo test --locked -p engine`. The registry accepts ordered JSON arrays with unique IDs per category. IDs use 1–48 lowercase ASCII letters, digits or underscores. Use readable words separated by underscores. Order matters for recommendations. Display strings must be trimmed, free of control characters and at most 200 bytes. Unknown fields fail. Validation errors name the file and definition or JSON location.

| Category | Fields and references |
| --- | --- |
| skills | id and attribute. The six attribute keys are strength, dexterity, constitution, intelligence, wisdom and charisma. |
| races | id, lore, capabilities, fixed trained skill IDs, extra open picks (0 or 1), names and surnames. Every pair must pass name validation. Suggestions still need live availability checks. |
| classes | id, lore, trained, choices for one selectable skill, proficiencies, three distinct specialization IDs, package IDs, default background ID and recommended allocation. |
| recommended | purchased in attribute order, plus_two and plus_one attribute keys. Presets spend 27 points. |
| backgrounds | id, lore, two distinct trained skills, capability, possessions, knowledge and hook. Possessions must work with every class. |
| traits | id, benefit, drawback and conflicts. A conflict declared on either side is binding. |
| items | id and requires, either null or a proficiency ID. |
| packages | id and ordered items. Each member must be usable with the class proficiencies. |
| specializations and proficiencies | Independent ID lists. A specialization belongs to one class. |

Quick Create selects the recommended background, allocation, first package, first eligible class skill, no traits and available replacements in catalog order. Resolve fixed grants in race, class and background order. A duplicate gives a replacement tied to the original source. If all offered class choices were already granted, choose any remaining skill. Human adaptability adds another choice. The exact presets, kit contents, trait pairs and replacement order are provisional authoring decisions.

Version 1 describes creation only. Preserve released IDs and existing grants. Store the resolved build, trained sources, version and item instances at confirmation. Never issue grants again on login. Keep a prior definition release available before changing semantics. Changes incompatible with existing data require a new version and explicit migration. The loader rejects unknown versions. Racial capabilities beyond training, traits, hooks, equipment effects and specialization abilities are descriptive until their relevant mechanics are approved and implemented.
