use super::*;
use game_rules::name_key;

struct Definition<'a> {
    sources: &'a Origins,
    kind: &'static str,
    id: &'a str,
}

impl Definition<'_> {
    fn error(&self, field: &str, message: &str) -> String {
        format!(
            "{}: {}.{}: {message}",
            self.sources.0[self.kind][self.id].display(),
            self.id,
            field
        )
    }
    fn opening(&self, value: &str) -> Result<(), String> {
        if value.is_empty()
            || value.trim() != value
            || value.len() > 600
            || value.chars().any(char::is_control)
        {
            return Err(self.error("opening", "expected a printable paragraph up to 600 bytes"));
        }
        Ok(())
    }
    fn text(&self, field: &str, value: &str) -> Result<(), String> {
        if value.trim() != value
            || !(1..=200).contains(&value.len())
            || value.chars().any(char::is_control)
        {
            return Err(self.error(field, "expected trimmed printable text of 1–200 bytes"));
        }
        Ok(())
    }
    fn refs(
        &self,
        field: &str,
        values: &[String],
        kind: &str,
        required: bool,
    ) -> Result<(), String> {
        if required && values.is_empty() {
            return Err(self.error(field, "empty selection"));
        }
        let mut seen = BTreeSet::new();
        for value in values {
            if !self.sources.0[kind].contains_key(value) {
                return Err(self.error(field, &format!("missing {kind} reference {value}")));
            }
            if !seen.insert(value) {
                return Err(self.error(field, &format!("repeated reference {value}")));
            }
        }
        Ok(())
    }
}
impl Origins {
    pub(super) fn validate(&self, d: &Definitions) -> Result<(), String> {
        macro_rules! entry {
            ($kind:literal,$value:ident) => {{
                let def = Definition {
                    sources: self,
                    kind: $kind,
                    id: &$value.id,
                };
                def.text("display_name", &$value.display_name)?;
                def
            }};
        }
        let mut order = BTreeSet::new();
        for skill in &d.skills {
            let def = entry!("skills", skill);
            if skill.recommendation_order == 0 || !order.insert(skill.recommendation_order) {
                return Err(def.error("recommendation_order", "expected unique positive priority"));
            }
        }
        for p in &d.proficiencies {
            entry!("proficiencies", p);
        }
        for item in &d.items {
            entry!("items", item).refs(
                "required_proficiencies",
                &item.required_proficiencies,
                "proficiencies",
                false,
            )?;
        }
        for kit in &d.packages {
            entry!("equipment/packages", kit).refs("items", &kit.items, "items", true)?;
        }
        for t in &d.traits {
            let def = entry!("traits/starting", t);
            def.text("pending_benefit", &t.pending_benefit)?;
            def.text("pending_drawback", &t.pending_drawback)?;
            def.refs("conflicts", &t.conflicts, "traits/starting", false)?;
            if t.conflicts.contains(&t.id) {
                return Err(def.error("conflicts", "cannot conflict with itself"));
            }
        }
        for b in &d.backgrounds {
            let def = entry!("backgrounds", b);
            def.opening(&b.opening)?;
            def.text("lore", &b.lore)?;
            def.text("pending_capability", &b.pending_capability)?;
            def.text("starting_knowledge", &b.starting_knowledge)?;
            def.text("adventure_hook", &b.adventure_hook)?;
            def.refs("trained_skills", &b.trained_skills, "skills", true)?;
            def.refs(
                "starting_possessions",
                &b.starting_possessions,
                "items",
                true,
            )?;
            if d.items.iter().any(|i| {
                b.starting_possessions.contains(&i.id) && !i.required_proficiencies.is_empty()
            }) {
                return Err(def.error("starting_possessions", "must be usable by every class"));
            }
        }
        for pool in &d.names {
            let def = Definition {
                sources: self,
                kind: "names",
                id: &pool.id,
            };
            for (field, values) in [
                ("given_names", &pool.given_names),
                ("surnames", &pool.surnames),
            ] {
                if !(1..=128).contains(&values.len())
                    || values
                        .iter()
                        .map(|s| s.to_ascii_lowercase())
                        .collect::<BTreeSet<_>>()
                        .len()
                        != values.len()
                {
                    return Err(def.error(field, "expected 1–128 distinct names"));
                }
            }
            for name in &pool.given_names {
                for surname in &pool.surnames {
                    if name_key(&format!("{name} {surname}")).is_err() {
                        return Err(def.error(
                            "given_names/surnames",
                            &format!("invalid suggestion {name} {surname}"),
                        ));
                    }
                }
            }
        }
        for race in &d.races {
            let def = entry!("races", race);
            def.opening(&race.opening)?;
            def.text("lore", &race.lore)?;
            def.text("description", &race.description)?;
            for text in &race.pending_capabilities {
                def.text("pending_capabilities", text)?;
            }
            def.refs("trained_skills", &race.trained_skills, "skills", false)?;
            def.refs(
                "name_pool",
                std::slice::from_ref(&race.name_pool),
                "names",
                true,
            )?;
            if race.additional_trained_skill_choices > 1 {
                return Err(def.error("additional_trained_skill_choices", "expected 0 or 1"));
            }
            if race.additional_trained_skill_choices == 0
                && race.trained_skills.is_empty()
                && race.pending_capabilities.is_empty()
            {
                return Err(def.error(
                    "pending_capabilities",
                    "race has no grants or intended capabilities",
                ));
            }
        }
        let mut used = BTreeSet::new();
        for class in &d.classes {
            let def = entry!("classes", class);
            def.opening(&class.opening)?;
            def.text("description", &class.description)?;
            def.refs("trained_skills", &class.trained_skills, "skills", true)?;
            def.refs("skill_options", &class.skill_options, "skills", true)?;
            def.refs(
                "equipment_proficiencies",
                &class.equipment_proficiencies,
                "proficiencies",
                false,
            )?;
            def.refs(
                "specializations",
                &class.specializations,
                "specializations",
                true,
            )?;
            def.refs(
                "starting_packages",
                &class.starting_packages,
                "equipment/packages",
                true,
            )?;
            def.refs(
                "recommended_background",
                std::slice::from_ref(&class.recommended_background),
                "backgrounds",
                true,
            )?;
            if class.recommended_attributes.allocation().remaining() != Ok(0) {
                return Err(def.error(
                    "recommended_attributes",
                    "expected valid bonuses and exactly 27 points",
                ));
            }
            for id in &class.specializations {
                if !used.insert(id) {
                    return Err(
                        def.error("specializations", &format!("shared specialization {id}"))
                    );
                }
            }
            for kit in d
                .packages
                .iter()
                .filter(|k| class.starting_packages.contains(&k.id))
            {
                for item in d.items.iter().filter(|i| kit.items.contains(&i.id)) {
                    if item
                        .required_proficiencies
                        .iter()
                        .any(|p| !class.equipment_proficiencies.contains(p))
                    {
                        return Err(def.error(
                            "equipment_proficiencies",
                            &format!("cannot use {} in {}", item.id, kit.id),
                        ));
                    }
                }
            }
            for race in &d.races {
                if race.trained_skills.len()
                    + usize::from(race.additional_trained_skill_choices)
                    + class.trained_skills.len()
                    + 3
                    > d.skills.len()
                {
                    return Err(def.error(
                        "trained_skills",
                        &format!("insufficient distinct choices for {}", race.id),
                    ));
                }
            }
        }
        for spec in &d.specializations {
            let def = entry!("specializations", spec);
            if !used.contains(&spec.id) {
                return Err(def.error("id", "unassigned specialization"));
            }
        }
        Ok(())
    }
}
