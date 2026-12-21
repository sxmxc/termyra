use super::*;

fn draw<'a, T>(rng: &mut Stream, pool: &'a [T]) -> Option<&'a T> {
    if pool.is_empty() {
        None
    } else {
        pool.get(rng.index(pool.len()))
    }
}
struct Plan<'a> {
    cargo: Option<(&'a String, &'a Custody)>,
    rescue: Option<(&'a String, &'a String)>,
    danger: Option<&'a String>,
    cause: Option<&'a Cause>,
    help: Option<(&'a String, &'a String)>,
    employer: &'a Employer,
    goal: Goal,
}
impl Incident {
    // Replay only private composition draws. Neither wording nor the number
    // of compatible narrative variants affects this stream.
    fn plan(&self, seed: u64, cfg: &Settings, followup: bool) -> Option<Plan<'_>> {
        let mut rng = Stream::new(seed ^ 0xf163);
        let mut n = rng.index(
            self.causes
                .iter()
                .map(|c| usize::from(c.weight))
                .sum::<usize>()
                .max(1),
        );
        let cause = self.causes.iter().find(|c| {
            if n < usize::from(c.weight) {
                true
            } else {
                n -= usize::from(c.weight);
                false
            }
        });
        let cargo = draw(&mut rng, &self.cargo).zip(draw(&mut rng, &self.custody));
        let rescue = draw(&mut rng, &self.captives).zip(draw(&mut rng, &self.barriers));
        let required = self
            .employers
            .iter()
            .flat_map(|e| &e.goals)
            .any(|g| matches!(g, Goal::Prevent | Goal::Contain));
        let danger = if required || rng.index(100) < usize::from(cfg.danger_percent) {
            draw(&mut rng, &self.dangers)
        } else {
            None
        };
        let help = if followup || rng.index(100) < usize::from(cfg.assistance_percent) {
            draw(&mut rng, &self.assistance)
                .and_then(|a| draw(&mut rng, &a.frightened).map(|t| (&a.speaker, t)))
        } else {
            None
        };
        let employer = draw(&mut rng, &self.employers)?;
        let goals: Vec<_> = employer
            .goals
            .iter()
            .copied()
            .filter(|g| !followup || *g != Goal::Explore)
            .collect();
        Some(Plan {
            cargo,
            rescue,
            danger,
            cause,
            help,
            employer,
            goal: *draw(&mut rng, &goals)?,
        })
    }
}
impl Director<'_> {
    pub(in crate::adventure) fn issue(&self, board: &mut Board, recent: &[String]) {
        let mut goals = vec![];
        for entry in &mut board.entries {
            let s = &mut entry.spec;
            let mut pool: Vec<_> = self
                .0
                .incidents
                .iter()
                .filter(|i| i.families.contains(&s.family))
                .collect();
            let mut rng = Stream::new(s.seed ^ 0xce83);
            let n = rng.index(pool.len().max(1));
            pool.rotate_left(n);
            if let Some((c, g)) = pool
                .into_iter()
                .filter_map(|c| Some((c, c.plan(s.seed, &self.0.director, s.followup)?.goal)))
                .min_by_key(|(c, g)| (recent.contains(&c.id), goals.contains(g)))
            {
                s.incident.clone_from(&c.id);
                s.goal = g;
                goals.push(g);
            }
        }
    }
    pub(in crate::adventure) fn populate_incident(
        &self,
        s: &Offer,
        rooms: &mut [Room],
        boss: usize,
    ) -> Result<(), Error> {
        use State::*;
        let b = self.0;
        let f = s.definition(b).ok_or(Error::InvalidDefinition)?;
        let c = s.incident(b).ok_or(Error::InvalidDefinition)?;
        let plan = c
            .plan(s.seed, &b.director, s.followup)
            .ok_or(Error::InvalidDefinition)?;
        let mut rng = Stream::new(s.seed ^ 0x34ab);
        let mut path = vec![0];
        let mut cursor = 0;
        while let Some(&i) = path.get(cursor) {
            cursor += 1;
            for edge in rooms[i]
                .links
                .iter()
                .flatten()
                .filter(|e| e.barrier == Barrier::Open)
            {
                let at = rooms[i].at.step(edge.dir);
                if let Some(j) = rooms.iter().position(|r| r.at == at)
                    && j != boss
                    && !path.contains(&j)
                {
                    path.push(j)
                }
            }
        }
        if path.len() < 3 {
            return Err(Error::InvalidDefinition);
        }
        let mut sites = Sites {
            rooms,
            path,
            rng: &mut rng,
            window: usize::from(b.director.placement),
        };
        if let Some((item, custody)) = plan.cargo {
            let i = sites.room(2, false)?;
            let holder = match custody {
                Custody::Loose => None,
                Custody::Held(id) => Some(add(
                    &mut sites.rooms[i],
                    id,
                    Custodian {
                        disposition: Disposition::Guarding,
                    },
                )?),
                Custody::Blocked(id) => {
                    Some(add(&mut sites.rooms[i], id, Obstacle { cleared: false })?)
                }
                Custody::Locked => {
                    // Use the family's actual container and key mechanics.
                    let key = f.exploration.key;
                    if !sites
                        .path
                        .iter()
                        .any(|&j| sites.rooms[j].objects.iter().any(|o| o.key == Some(key)))
                    {
                        let j = sites.room(3, true)?;
                        let mut page =
                            super::super::generation::feature(f, Kind::BookPage, sites.rng, None)?;
                        page.key = Some(key);
                        sites.rooms[j].objects.push(page);
                    }
                    let existing = sites.rooms[i].objects.iter().find(|o| {
                        f.objects
                            .iter()
                            .any(|d| d.id == o.id && d.kind == Kind::Chest)
                    });
                    let avoid = existing
                        .filter(|o| {
                            f.objects
                                .iter()
                                .any(|d| d.kind == Kind::Chest && d.id != o.id)
                        })
                        .map(|o| o.id.as_str());
                    let mut chest =
                        super::super::generation::feature(f, Kind::Chest, sites.rng, avoid)?;
                    chest.locked = true;
                    chest.requires = Some(key);
                    let slot = sites.rooms[i].objects.len();
                    sites.rooms[i].objects.push(chest);
                    Some(slot as u8)
                }
            };
            add(&mut sites.rooms[i], item, Cargo { holder })?;
        }
        if let Some((person, block)) = plan.rescue {
            let r = sites.select(2, false)?;
            let barrier = add(r, block, Obstacle { cleared: false })?;
            add(r, person, Captive { barrier })?;
        }
        if let Some(id) = plan.danger {
            // A local introduction identifies a threatened approach before the first patrol.
            let approach =
                if s.followup {
                    sites.path.iter().copied().skip(1).find(|&i| {
                        sites.rooms[i].enemy.is_none() && sites.rooms[i].objects.len() < 8
                    })
                } else {
                    None
                };
            let i = match approach {
                Some(i) => i,
                None => sites.room(1, false)?,
            };
            add(&mut sites.rooms[i], id, Danger { disabled: false })?;
        }
        if let Some(d) = &c.dispute {
            let r = sites.select(3, false)?;
            add(r, &d.document, Document)?;
            for id in &d.parties {
                add(r, id, Party { accepted: false })?;
            }
        }
        if let Some(cause) = plan.cause {
            add(
                sites.select(1, false)?,
                &cause.evidence,
                Evidence { proven: false },
            )?;
            add(sites.select(1, true)?, &cause.witness, Witness)?;
        }
        if let Some((speaker, animal)) = plan.help {
            let r = sites.select(2, true)?;
            let subject = add(r, animal, Animal { frightened: true })?;
            add(r, speaker, Handler { subject })?;
        }
        Ok(())
    }
}
struct Sites<'a> {
    rooms: &'a mut [Room],
    path: Vec<usize>,
    rng: &'a mut Stream,
    window: usize,
}
impl Sites<'_> {
    fn room(&mut self, need: usize, entry: bool) -> Result<usize, Error> {
        let mut eligible: Vec<_> = self
            .path
            .iter()
            .copied()
            .skip(usize::from(!entry))
            .filter(|&i| self.rooms[i].objects.len() + need <= 8)
            .take(self.window)
            .collect();
        if eligible.is_empty() {
            return Err(Error::InvalidDefinition);
        }
        let shift = self.rng.index(eligible.len());
        eligible.rotate_left(shift);
        eligible
            .into_iter()
            .min_by_key(|&i| {
                self.rooms[i]
                    .objects
                    .iter()
                    .filter(|o| o.state.is_some())
                    .count()
            })
            .ok_or(Error::InvalidDefinition)
    }
    fn select(&mut self, n: usize, entry: bool) -> Result<&mut Room, Error> {
        let i = self.room(n, entry)?;
        Ok(&mut self.rooms[i])
    }
}
fn add(r: &mut Room, id: &str, state: State) -> Result<u8, Error> {
    let slot = u8::try_from(r.objects.len()).map_err(|_| Error::Limit)?;
    if slot >= 8 {
        return Err(Error::InvalidDefinition);
    }
    r.objects.push(Object {
        id: id.into(),
        state: Some(state),
        ..Object::default()
    });
    Ok(slot)
}
impl Board {
    pub(in crate::adventure) fn refer(
        &mut self,
        b: &Book,
        family: &str,
        previous: &str,
    ) -> Result<(), Error> {
        let index = self
            .entries
            .iter()
            .position(|e| e.spec.family == family)
            .unwrap_or(0);
        let s = &mut self
            .entries
            .get_mut(index)
            .ok_or(Error::InvalidDefinition)?
            .spec;
        let f = b
            .families
            .iter()
            .find(|f| f.id == family)
            .ok_or(Error::InvalidDefinition)?;
        if s.family != family {
            s.family.clone_from(&f.id);
            s.name = f.names[Stream::new(s.seed ^ 0xa11).index(f.names.len())].clone();
        }
        s.followup = true;
        let mut single = Board::from_offers([s.clone()], 0);
        Director::new(b).issue(&mut single, &[previous.into()]);
        *s = single.entries.pop().ok_or(Error::InvalidDefinition)?.spec;
        Ok(())
    }
}
impl Offer {
    pub fn task(&self, b: &Book) -> Option<String> {
        let c = self.incident(b)?;
        let plan = c.plan(self.seed, &b.director, self.followup)?;
        let name = |id: &str| b.entity(id).map(|e| e.name.as_str());
        Some(match self.goal {
            Goal::Recover => format!("Recover the {}", name(plan.cargo?.0)?),
            Goal::Rescue => format!("Free the {}", name(plan.rescue?.0)?),
            Goal::Investigate => format!("Investigate {}", c.title),
            Goal::Contain => format!("Contain the {}", name(plan.danger?)?),
            Goal::Prevent => format!("Disable the {}", name(plan.danger?)?),
            Goal::Negotiate => format!("Settle {}", c.title),
            Goal::Explore => "Defeat the Keeper".into(),
        })
    }
    pub fn request<'a>(&self, b: &'a Book) -> Option<&'a str> {
        Some(
            &self
                .incident(b)?
                .plan(self.seed, &b.director, self.followup)?
                .employer
                .request,
        )
    }
    pub fn brief(&self, b: &Book) -> Option<String> {
        let request = self.request(b)?;
        Some(match self.other_terms(b) {
            Some(terms) => format!("{request} {terms}"),
            None => request.into(),
        })
    }
    pub fn other_terms(&self, b: &Book) -> Option<String> {
        if self.goal != Goal::Explore {
            return None;
        }
        let f = self.definition(b)?;
        let alternative = match f.alternative {
            Some(Alternative::Survey) => " or map all but one room and reach the entrance",
            Some(Alternative::Patrol) => " or clear the patrols",
            None if f.accord.is_some() => " or reach an accord",
            None => "",
        };
        Some(format!("Defeat the Keeper{alternative}."))
    }
    pub(super) fn conclusion<'a>(&self, b: &'a Book) -> Option<&'a str> {
        Some(
            &self
                .incident(b)?
                .plan(self.seed, &b.director, self.followup)?
                .cause?
                .conclusion,
        )
    }
    pub(super) fn valid_offer(&self, b: &Book) -> bool {
        (5..=22).contains(&self.size)
            && self
                .definition(b)
                .is_some_and(|f| f.names.contains(&self.name))
            && self
                .incident(b)
                .and_then(|c| c.plan(self.seed, &b.director, self.followup))
                .is_some_and(|p| p.goal == self.goal)
    }
}
