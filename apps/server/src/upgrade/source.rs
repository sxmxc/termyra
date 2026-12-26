//! The only reader of resolved play 30 data. Site membership is reconstructed
//! from the persisted instances. No map, encounter or stream is generated here.
use super::*;
use engine::adventure::{Condition, Reward};
use serde_json::json;

pub(super) const PIN: &str = "bebc1c0e57c5b2a409ffa296e53b6742880620bc8b1f33bc9d5ec11a7dfde499";

/// Normalize retired fields under their original compatibility rules. All
/// other content uses the same normalization as the current catalogue.
pub(super) fn mechanical(mut book: Value) -> Option<Value> {
    for incident in book["incidents"].as_array_mut()? {
        incident.as_object_mut()?.remove("title");
        for c in incident["causes"].as_array_mut()? {
            c.as_object_mut()?.remove("conclusion");
        }
        incident.as_object_mut()?.remove("report");
    }
    for family in book["families"].as_array_mut()? {
        family.as_object_mut()?.remove("objective");
        if family["accord"].is_string() {
            family["accord"] = Value::Bool(true);
        }
    }
    let mut sites = std::mem::replace(&mut book["sites"], json!([]));
    for site in sites.as_array_mut()? {
        site["proposal"] = Value::Bool(site["proposal"].is_string());
        for e in site["employers"].as_array_mut()? {
            e.as_object_mut()?.remove("request");
        }
    }
    book["requests"] = json!([]);
    let home = book.as_object_mut()?.remove("tavern")?;
    book["home"] = home;
    let mut book = game_content::mechanical(book)?;
    let home = book.as_object_mut()?.remove("home")?;
    book["tavern"] = home;
    book.as_object_mut()?.remove("requests");
    book["sites"] = sites;
    Some(book)
}

fn list(v: &Value) -> Result<&[Value]> {
    v.as_array()
        .map(Vec::as_slice)
        .context("Missing catalogue list")
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().context("Missing catalogue label")
}
fn lookup<'a>(rows: &'a Value, id: &Value) -> Result<&'a Value> {
    list(rows)?
        .iter()
        .find(|v| v["id"] == *id)
        .context("Missing catalogue reference")
}

pub(super) fn expedition(book: &Value, run: &mut Value) -> Result<()> {
    let mut spec = run["spec"].take();
    if spec["source"] == "Generated" {
        let family = lookup(&book["families"], &spec["family"])?;
        if spec["quest"]["goal"] == "Explore" {
            ensure!(
                run["alternative"] == family["alternative"],
                "Inconsistent reward options"
            );
        } else {
            ensure!(run["alternative"].is_null(), "Unexpected reward options");
        }
        offer(book, &mut spec, Some(&run["rooms"]))?;
        let groups = list(&run["groups"])?;
        spec["mobile"] = groups.iter().any(|g| g["guardian"] == false).into();
        let mut featured = groups.iter().filter(|g| g["guardian"] == true);
        spec["featured"] = featured.next().map_or(Value::Null, |g| g["lead"].clone());
        ensure!(featured.next().is_none(), "Ambiguous featured group");
    }
    // The old interaction goals were monotonic and cannot trigger again.
    run["prize_claimed"] = false.into();
    run["spec"] = spec;
    run.as_object_mut()
        .context("Invalid expedition")?
        .remove("alternative");
    let mut fact = None;
    for room in list(&run["rooms"])? {
        for o in list(&room["objects"])? {
            let s = &o["state"];
            if s["proven"].is_boolean() {
                ensure!(
                    fact.replace(s["key"].clone()).is_none(),
                    "Ambiguous information"
                );
            }
        }
    }
    for room in run["rooms"].as_array_mut().context("Invalid rooms")? {
        let objects = room["objects"].as_array_mut().context("Invalid objects")?;
        let keys: Vec<_> = objects.iter().map(|o| o["state"]["key"].clone()).collect();
        for o in objects {
            let contacted = o["tried"]
                .as_array()
                .is_some_and(|actions| actions.iter().any(|a| a == "talk"));
            if let Some(s) = o.get_mut("state") {
                s["contacted"] = contacted.into();
                let reference = s
                    .as_object_mut()
                    .context("Malformed state")?
                    .remove("reference")
                    .context("Missing reference")?;
                let slot: Option<usize> = serde_json::from_value(reference)?;
                s["support"] = match slot {
                    Some(n) => {
                        let key = keys
                            .get(n)
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .context("Missing reference target")?;
                        serde_json::to_value(Condition::Read(key.into()))?
                    }
                    None => Value::Null,
                };
                s["knows"] = if s["knows"].as_bool().context("Invalid knowledge")? {
                    fact.clone().context("Missing subject")?
                } else {
                    Value::Null
                };
            }
        }
    }
    Ok(())
}

/// An unaccepted posting only stored a setting. Carry over its required sites
/// and one compatible source of information. In an active expedition the
/// resolved choices, including optional sites, always take precedence.
pub(super) fn offer(book: &Value, spec: &mut Value, rooms: Option<&Value>) -> Result<()> {
    ensure!(spec.get("sites").is_none(), "Duplicate placement data");
    if rooms.is_none() {
        spec["mobile"] = true.into();
        if spec["quest"]["goal"] == "Explore" {
            spec["featured"] = lookup(&book["families"], &spec["family"])?["boss"].clone();
        }
    }
    let mut objects = Vec::new();
    if let Some(rooms) = rooms {
        for room in list(rooms)? {
            objects.extend(list(&room["objects"])?);
        }
    }
    let present = |site: &Value| {
        site["members"].as_array().is_some_and(|ms| {
            ms.iter().all(|m| {
                objects.iter().any(|o| {
                    o["state"]["key"] == m["key"]
                        && m["choose"]
                            .as_array()
                            .is_some_and(|ids| ids.contains(&o["id"]))
                })
            })
        })
    };
    let mut sites = Vec::new();
    let mut speaker = None;
    for site in list(&book["sites"])? {
        if site["chance"].is_string() && present(site) {
            sites.push(site);
        }
    }
    if let Some(q) = spec.get("quest") {
        let incident = lookup(&book["incidents"], &q["incident"])?;
        let setting = lookup(&book["settings"], &q["setting"])?;
        let family = lookup(&book["families"], &spec["family"])?;
        ensure!(
            list(&setting["families"])?.contains(&spec["family"])
                && list(&incident["families"])?.contains(&spec["family"]),
            "Mismatched posting"
        );
        for id in list(&setting["sites"])? {
            let site = lookup(&book["sites"], id)?;
            if site["chance"].is_null() {
                sites.push(site);
            }
        }
        if incident["add"].is_string() {
            sites.push(lookup(&book["sites"], &incident["add"])?);
        }
        let mut conclusion = None;
        let causes = list(&incident["causes"])?;
        for cause in causes {
            let site = lookup(&book["sites"], &cause["trace"])?;
            if rooms.is_none() || present(site) {
                sites.push(site);
                conclusion = Some(text(&cause["conclusion"])?);
                // The published play 31 catalogue has a companion site
                // for each trace. Its dependencies already belong to this
                // posting. Never add a speaker to an accepted expedition.
                if rooms.is_none() && q["goal"] == "Investigate" {
                    speaker = Some(format!("{}_account", text(&cause["trace"])?));
                }
                break;
            }
        }
        ensure!(
            causes.is_empty() || conclusion.is_some(),
            "Missing placed evidence"
        );
        let employer = sites
            .iter()
            .flat_map(|s| s["employers"].as_array().into_iter().flatten())
            .find(|e| {
                e["source"] == q["employer"]
                    && e["goals"].as_array().is_some_and(|goals| {
                        goals
                            .iter()
                            .any(|g| g["change"] == q["goal"] && g["targets"] == q["targets"])
                    })
            })
            .context("Missing original reward")?;
        let mut all = Vec::new();
        let mut any = Vec::new();
        let goal = text(&q["goal"])?;
        let name = objects
            .iter()
            .find(|o| o["state"]["key"].is_string() && o["state"]["key"] == q["targets"][0])
            .map(|o| lookup(&book["entities"], &o["id"]).and_then(|e| text(&e["name"])))
            .transpose()?;
        let mut task = match goal {
            "Recover" => format!("Recover the {}", name.unwrap_or("consignment")),
            "Rescue" if rooms.is_none() => "Reach the missing party and speak to them".to_owned(),
            "Rescue" => format!("Free the {}", name.context("Missing party")?),
            "Contain" => format!("Contain the {}", name.unwrap_or("source")),
            "Prevent" => format!("Disable the {}", name.unwrap_or("charge")),
            "Investigate" => format!("Investigate {}", text(&incident["title"])?),
            "Negotiate" => format!("Settle {}", text(&incident["title"])?),
            "Explore" => String::new(),
            _ => bail!("Unknown objective"),
        };
        if goal == "Explore" {
            let boss = text(&family["boss"])?;
            let enemy = lookup(&book["enemies"], &family["boss"])?;
            task = format!("Defeat {}", text(&enemy["name"])?);
            any.push(Condition::Defeated(boss.into()));
            if family["accord"].is_string() {
                task.push_str(" or negotiate peace");
                any.push(Condition::Peace(boss.into()));
            }
            match family["alternative"].as_str() {
                Some("Survey") => {
                    task.push_str(" or map all but one room and return");
                    any.push(Condition::Survey(1))
                }
                Some("Patrol") => {
                    task.push_str(" or clear the patrols");
                    any.push(Condition::Cleared)
                }
                Some(_) => bail!("Unknown alternative"),
                None => {}
            }
        }
        for target in list(&q["targets"])? {
            let k = text(target)?.to_owned();
            // A fresh departure can now put the party in an open room.
            // Existing runs keep the accepted access-only condition.
            if rooms.is_none() && goal == "Rescue" {
                all.push(Condition::Contacted(k.clone()));
            }
            all.push(match goal {
                "Recover" => Condition::Collected(k),
                "Rescue" => Condition::Accessible(k),
                "Investigate" => Condition::Learned(k),
                "Negotiate" => Condition::Friendly(k),
                "Prevent" | "Contain" => Condition::Disabled(k),
                _ => bail!("Invalid target"),
            });
        }
        let ending = if goal == "Investigate" {
            conclusion.context("Missing conclusion")?.to_owned()
        } else {
            format!("{} · complete", text(&incident["title"])?)
        };
        let reward = Reward {
            id: text(&q["incident"])?.to_owned(),
            source: serde_json::from_value(q["employer"].clone())?,
            followup: serde_json::from_value(q["followup"].clone())?,
            bounty: serde_json::from_value(q["bounty"].clone())?,
            all,
            any,
            task,
            request: format!(
                "{} {}",
                text(&incident["report"])?,
                text(&employer["request"])?
            ),
            ending,
            skill: text(&incident["skill"])?.to_owned(),
            finish: serde_json::from_value(employer["finish"].clone())?,
        };
        spec["quest"] = serde_json::to_value(reward)?;
    }
    spec["sites"] = Value::Array(
        sites
            .iter()
            .map(|s| s["id"].clone())
            .chain(speaker.map(Value::String))
            .collect(),
    );
    Ok(())
}
