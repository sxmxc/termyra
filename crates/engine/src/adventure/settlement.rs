//! One resolution per expedition, applied to the command's private candidate.
use super::*;
use std::collections::BTreeMap;

impl Outcome {
    /// Qualifying interaction before checking local or persistent credit.
    pub fn earns_credit(&self) -> bool {
        self.discovery
            || self.check.as_ref().is_some_and(|(_, _, roll)| {
                matches!(roll.degree(false), Degree::Success | Degree::Exceptional)
            })
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpeditionRecord {
    pub(super) recent: Vec<String>,
    pub receipt: Option<Receipt>,
    pub memorials: Vec<String>,
    pub previous: Vec<Receipt>,
    pub favors: BTreeMap<String, u32>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub story: Vec<String>,
    pub summary: String,
    pub trail: Vec<usize>,
    pub spent: u32,
    pub abandoned: bool,
    pub xp: u32,
    pub lost: bool,
    pub gold: u32,
    pub bounty: u16,
    pub keys: Vec<Key>,
    pub finds: Vec<Stack>,
}

impl ExpeditionRecord {
    pub(super) fn archive(&mut self) {
        if let Some(last) = self.receipt.take() {
            self.previous.insert(0, last);
            self.previous.truncate(8);
        }
    }

    fn remember(&mut self, text: String) {
        self.memorials.insert(0, text);
        self.memorials.truncate(8);
    }
}

pub(super) enum Exit {
    Extract,
    Abandon,
    Defeat(Fate, Roll),
}

impl Game {
    pub(super) fn settle(&mut self, b: &Book, exit: Exit) -> Result<Event, Error> {
        let route = self.route(b);
        let lost = !matches!(exit, Exit::Extract);
        let completed = !lost && route.is_some();
        let exploring = matches!(&self.context,Context::Dungeon(d) if d.spec.generated().is_some_and(|s|!s.has_quest()));
        let refresh = completed
            || !lost
                && matches!(&self.context,Context::Dungeon(d) if d.battles>0||!d.credited.is_empty());
        let ending = if completed
            && let Context::Dungeon(run) = &self.context
            && let Some(a) = run.spec.adventure(b).filter(|a| !a.endings.is_empty())
        {
            let mut eligible = a.endings.iter().filter(|e| e.when.allows(self));
            let selected = eligible.next().ok_or(Error::InvalidDefinition)?;
            if eligible.next().is_some() {
                return Err(Error::InvalidDefinition);
            }
            Some(selected)
        } else {
            None
        };
        let unfinished = match &self.context {
            Context::Dungeon(run) if !completed && !matches!(exit, Exit::Defeat(Fate::Died, _)) => {
                run.spec
                    .adventure(b)
                    .and_then(|a| ConditionalText::select(&a.unfinished, self))
            }
            _ => None,
        };
        let Context::Dungeon(old) = std::mem::replace(&mut self.context, Context::Fallen) else {
            return Err(Error::Unavailable);
        };

        let abandoned = matches!(exit, Exit::Abandon);
        let result = match exit {
            Exit::Extract if exploring && old.position == 0 && old.trail.len() > 1 => "Returned",
            Exit::Extract if completed => "Complete",
            Exit::Extract if old.position == 0 && old.rooms.iter().skip(1).any(|r| r.visited) => {
                "Withdrew"
            }
            Exit::Extract => return Err(Error::Unavailable),
            Exit::Abandon => "Abandoned",
            Exit::Defeat(..) => "Defeat",
        };
        let xp = if completed {
            old.completion_xp(b)?
        } else {
            old.earned
        };
        let bounty = if completed { old.spec.bounty() } else { 0 };
        let gold = old
            .gold
            .checked_add(u32::from(bounty))
            .ok_or(Error::Limit)?;
        if !lost {
            self.gold = self.gold.checked_add(u64::from(gold)).ok_or(Error::Limit)?;
        }
        self.xp = self.xp.checked_add(u64::from(xp)).ok_or(Error::Limit)?;
        if let Some(team) = &mut self.company {
            team.award(xp, b.progression.floor(self.xp))?;
            if refresh {
                team.refresh(b, self.xp)?;
            }
        }
        if matches!(exit, Exit::Defeat(Fate::Stabilized, _)) {
            recovery::rally(&mut self.hero, self.company.as_mut(), b, false)?;
        }
        let finds = self.settle_possessions(b, &old, lost)?;
        let mut summary = format!(
            "{} / {result} / +{xp} XP / {}{} g / rooms {}, fights {}, discoveries {}, doses {} / stacks {} {}",
            old.spec.name(b).ok_or(Error::InvalidDefinition)?,
            if lost { "lost " } else { "+" },
            gold,
            old.trail.len(),
            old.battles,
            old.credited.len(),
            old.used,
            finds.len(),
            if lost { "lost" } else { "secured" }
        );
        if !lost && let Some(route @ (Route::Patrol | Route::Survey)) = route {
            summary.push_str(&format!(" / {}", route.label()));
        }
        if old.accord() {
            summary.push_str(" / peace agreed");
        } else if old.guardian_defeated() {
            summary.push_str(" / guardian defeated");
        }
        if let Some(f) = old.spec.generated().and_then(|c| c.definition(b))
            && let Some(relief) = &f.relief
        {
            if old.relief_failed(f) {
                summary.push_str(" / aid failed");
            } else if old.helped(f) && completed {
                let standing = self.record.favors.entry(f.id.clone()).or_default();
                *standing = standing.checked_add(1).ok_or(Error::Limit)?;
                summary.push_str(&format!(" / {} favor {}", relief.group, standing));
            }
        }

        let director = Director::new(b);
        let (mut story, referral) = if exploring {
            (vec![], false)
        } else if let Some(c) = old.spec.generated() {
            let case = c.incident(b).ok_or(Error::InvalidDefinition)?;
            let outcome = if let Some(route) = route.filter(|_| !lost) {
                old.route_ending(b, route).ok_or(Error::InvalidDefinition)?
            } else {
                format!(
                    "Unfinished assignment · {}. No bounty.",
                    c.task(b).ok_or(Error::InvalidDefinition)?
                )
            };
            let mut story = vec![
                case.title.clone(),
                c.task(b).ok_or(Error::InvalidDefinition)?,
                outcome,
            ];
            if c.quest.as_ref().is_some_and(|q| q.source.is_some()) {
                story.insert(0, c.request(b).ok_or(Error::InvalidDefinition)?);
                if completed
                    && let Some((quest, outcome)) =
                        c.employer(b).ok_or(Error::InvalidDefinition)?.finish
                {
                    self.story.finish(quest, outcome)?;
                }
            }
            let referral = completed && old.earned_referral() && director.referral(c);
            if referral {
                self.inventory.account.referred = true;
                summary.push_str(" / referral");
                story.push("An ally sends a referral.".into());
            }
            if refresh {
                self.record.recent.insert(0, case.id.clone());
                self.record.recent.truncate(director.memory());
            }
            (story, referral)
        } else {
            let a = old.spec.adventure(b).ok_or(Error::InvalidDefinition)?;
            if completed {
                if !self.story.finished.insert(a.id) {
                    return Err(Error::Unavailable);
                }
                if let Some(n) = &a.completed {
                    self.story.decisions.insert(n.clone());
                }
            }
            if !lost && let Some(n) = &a.returned {
                self.story.decisions.insert(n.clone());
            }
            let mut story = vec![a.objective.clone(), result.into()];
            if let Some(text) = unfinished {
                story.push(text.to_owned());
            }
            (story, false)
        };
        if let Some(e) = ending {
            self.story.finish(e.quest, e.outcome)?;
            self.story.opening = old
                .spec
                .adventure(b)
                .is_some_and(|a| !a.return_lines.is_empty());
            story.push(e.text.clone());
        }
        let mut crew = String::from("Company · You");
        if let Some(team) = &self.company {
            for member in team.active() {
                crew.push_str(&format!(" · {}", member.name));
            }
        }
        story.push(crew);
        story.extend(old.findings);
        self.record.receipt = Some(Receipt {
            story,
            summary,
            abandoned,
            trail: old.trail,
            spent: old.used,
            xp,
            lost,
            gold: old.gold,
            bounty,
            keys: old.keys,
            finds,
        });
        if !matches!(exit, Exit::Defeat(Fate::Died, _)) {
            if refresh || self.board.entries.is_empty() {
                self.return_home(b)?;
            } else {
                self.context = Context::Home;
            }
            if refresh {
                self.restock(b)?;
            }
            if referral && let Some(c) = old.spec.generated() {
                let terms = c.quest.as_ref().ok_or(Error::InvalidDefinition)?;
                self.board.refer(b, &c.family, &terms.incident)?;
            }
        }
        Ok(match exit {
            Exit::Extract => Event::Returned {
                gold,
                xp,
                completed,
                explored: exploring,
            },
            Exit::Abandon => Event::Abandoned(xp),
            Exit::Defeat(fate, roll) => Event::Saved {
                roll,
                result: Some(fate),
                saves: old.saves,
            },
        })
    }
}

impl Game {
    // Record the final decision and any health changes before memorial events.
    // Normal revival belongs to this same candidate, before the command commits.
    pub(super) fn finish_recovery(
        &mut self,
        book: &Book,
        hard: bool,
        events: &mut Vec<Event>,
    ) -> Result<(), Error> {
        if !hard {
            if self.context == Context::Fallen {
                recovery::rally(&mut self.hero, self.company.as_mut(), book, false)?;
                self.return_home(book)?;
            }
            return Ok(());
        }
        let policy = &book.progression;
        let Some(t) = &mut self.company else {
            return Ok(());
        };
        if self.context == Context::Fallen {
            return Ok(());
        }
        for m in t
            .members
            .extract_if(.., |m| m.hero.health.wounds >= policy.fatal_wounds)
        {
            t.company.dismiss(m.id).map_err(|_| Error::Unavailable)?;
            self.inventory.reclaim(m.kit);
            let text = format!(
                "In memory of {} / Lv {} {} / {} XP",
                m.name, m.hero.level, m.hero.class, m.xp
            );
            self.record.remember(text);
            events.push(Event::LostMember(m.name))
        }
        Ok(())
    }
}
