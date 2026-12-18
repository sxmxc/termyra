use super::super::{creation::Step, play::ScreenMode, roster::Mode};
use super::*;
use protocol::creation::Category;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::Tabs,
};

impl Form {
    pub(in crate::accounts) fn profile_tabs(&self) -> Option<[&'static str; 4]> {
        match &self.roster.as_ref()?.mode {
            Mode::Create(e) => match e.step {
                Step::Options(Category::Class, ..) => {
                    Some(["Overview", "Training", "Equipment", "Progression"])
                }
                Step::Review(_) => Some(["Summary", "Attributes", "Training", "Equipment"]),
                _ => None,
            },
            Mode::Sheet(s, _) if s.profile.is_some() => {
                Some(["Overview", "Attributes", "Skills", "Equipment"])
            }
            Mode::Play(p)
                if p.mode == ScreenMode::Sheet
                    && p.sheet.profile.is_some()
                    && p.social.focus == super::super::social::Focus::Game =>
            {
                Some(["Overview", "Attributes", "Skills", "Equipment"])
            }
            _ => None,
        }
    }
    pub(super) fn tabs(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) -> Rect {
        let Some(names) = self.profile_tabs() else {
            return area;
        };
        let [tabs, body] = Layout::vertical([Length(1), Fill(1)]).areas(area);
        let compact = usize::from(tabs.width) < names.iter().map(|v| v.len()).sum::<usize>() + 5;
        let mut x = tabs.x;
        let labels = names
            .iter()
            .enumerate()
            .map(|(i, &name)| {
                let text = if compact {
                    match name {
                        "Overview" => "Info",
                        "Summary" => "Main",
                        "Attributes" => "Stats",
                        "Equipment" => "Gear",
                        "Training" => "Train",
                        "Progression" => "Path",
                        _ => name,
                    }
                } else {
                    name
                };
                let label = if self.profile_tab == i {
                    format!("[{text}]")
                } else {
                    text.to_owned()
                };
                #[cfg(target_arch = "wasm32")]
                self.tabs.borrow_mut().push((
                    Rect::new(x, tabs.y, label.len() as u16, 1),
                    i,
                    name.to_owned(),
                ));
                x += label.len() as u16 + 1;
                label
            })
            .collect::<Vec<_>>();
        f.render_widget(
            Tabs::new(labels)
                .padding("", "")
                .divider(" ")
                .style(t.muted)
                .highlight_style(t.selected)
                .select(self.profile_tab),
            tabs,
        );
        body
    }
    pub(super) fn profile(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) -> bool {
        let Some(r) = &self.roster else { return false };
        let (sheet, scene, title) = match &r.mode {
            Mode::Play(p) if p.mode == ScreenMode::Sheet => {
                (&p.sheet, Some(&*p.scene), "Character sheet")
            }
            Mode::Sheet(s, selected) => {
                (s, None, if *selected { "Selected" } else { "Inspection" })
            }
            _ => return false,
        };
        let Some(row) = r.page.rows.get(r.selected) else {
            return false;
        };
        let inner = panel(f, area, t, &format!("{title}  /  {}", row.name), true);
        let body = self.tabs(f, inner, t);
        let [body, bars] = Layout::vertical([
            Fill(1),
            Length(
                if scene.is_some()
                    || row
                        .summary
                        .as_deref()
                        .and_then(|s| s.readiness.as_ref())
                        .is_some()
                {
                    2
                } else {
                    0
                },
            ),
        ])
        .areas(body);
        let mut p = sheet::Pane::new(t, body.width.into());
        if let Some(b) = sheet.profile.as_deref() {
            match self.profile_tab {
                1 => p.allocation(b),
                2 => p.training(b),
                3 => p.equipment(b, true),
                _ => {
                    if let Some(v) = &sheet.pronouns {
                        p.pair("Pronouns", v)
                    }
                    p.origin(b);
                    p.pair("Level", row.level.unwrap_or_default());
                    p.text(
                        format!("{} trained skills   {} items", sheet.trained, sheet.items),
                        t.muted,
                    );
                    if let Some(s) = scene {
                        p.text(
                            format!("AC {}   {} gold   {} XP", s.armor, s.gold, s.xp),
                            t.warning,
                        );
                    }
                    p.traits(b);
                }
            }
        } else {
            p.stats(&sheet.attributes);
            p.text(
                format!("{} trained skills   {} items", sheet.trained, sheet.items),
                t.muted,
            );
            p.text("Detailed grants unavailable.", t.muted);
        }
        gameplay::reading(f, body, p.lines, &self.profile_scroll[self.profile_tab], t);
        if let Some(s) = scene {
            gameplay::meters(f, bars, t, s)
        } else if let Some(v) = row.summary.as_deref().and_then(|s| s.readiness.as_ref()) {
            gameplay::draw_meters(
                f,
                bars,
                t,
                (v.hp, v.max_hp),
                (&v.resource, v.points, v.capacity),
            );
        }
        true
    }
    pub(super) fn region(&self, _area: Rect, _index: usize, _label: &str) {
        #[cfg(target_arch = "wasm32")]
        self.regions
            .borrow_mut()
            .push((_area, _index, _label.to_owned()));
    }
}
