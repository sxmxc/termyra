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
        let saved = row.summary.as_deref().and_then(|s| s.readiness.as_ref());
        let resources = scene
            .map(|s| {
                (
                    (s.hp, s.max_hp),
                    (s.resource.as_str(), s.points, s.capacity),
                    s.armor,
                )
            })
            .or_else(|| {
                saved.map(|v| {
                    (
                        (v.hp, v.max_hp),
                        (v.resource.as_str(), v.points, v.capacity),
                        v.armor,
                    )
                })
            });
        let wide = resources.is_some() && area.width >= 74 && area.height >= 14;
        let width = area.width.min(if wide { 96 } else { 46 });
        let area = area.centered(Length(width), Fill(1));
        let side = if wide { (width * 2 / 5).max(30) } else { 0 };
        let [main, status] = Layout::horizontal([Fill(1), Length(side)])
            .spacing(u16::from(wide))
            .areas(area);
        let body_width = main.width.saturating_sub(4);
        let heading = if title.width() + row.name.width() + 6 <= usize::from(body_width) {
            format!("{title}  /  {}", row.name)
        } else {
            title.to_owned()
        };
        let mut p = sheet::Pane::new(t, body_width.into());
        if heading == title {
            p.text(&row.name, t.title);
        }
        let mut stats = sheet::Pane::new(
            t,
            if wide {
                (side - 4).into()
            } else {
                body_width.into()
            },
        );
        if let Some(level) = row.level {
            stats.pair("Level", level);
        }
        if let Some(s) = scene {
            stats.pair("Experience", &s.xp);
        }
        if let Some((_, _, armor)) = resources {
            stats.pair("Armor class", armor);
        }
        if let Some(s) = scene {
            stats.title("Supplies");
            stats.pair("Gold", &s.gold);
            stats.pair("Tonics", s.tonics);
        }
        let summary = |p: &mut sheet::Pane<'_>| {
            p.stats(&sheet.attributes);
            let items = if sheet.items == 1 { "item" } else { "items" };
            p.text(
                format!("{} trained skills   {} {items}", sheet.trained, sheet.items),
                t.muted,
            );
        };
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
                    if !wide {
                        p.lines.append(&mut stats.lines);
                    }
                    p.title("Attributes");
                    summary(&mut p);
                    p.traits(b);
                }
            }
        } else {
            if !wide {
                p.lines.append(&mut stats.lines);
            }
            summary(&mut p);
            p.text("Detailed grants unavailable.", t.muted);
        }
        // Size short sheets to their contents. Long grants keep the full reading area.
        let height = (p.lines.len() + 4)
            .max(stats.lines.len() + 6)
            .max(14)
            .min(area.height.into()) as u16;
        let main = main.centered(Fill(1), Length(height));
        let inner = panel(f, main, t, &heading, true);
        let mut body = self.tabs(f, inner, t);
        if let Some((hp, pool, _)) = resources {
            let bars = if wide {
                let side = panel(
                    f,
                    status.centered(Fill(1), Length(height)),
                    t,
                    "STATUS",
                    false,
                );
                let [_, bars, _, values] =
                    Layout::vertical([Length(1), Length(2), Length(1), Fill(1)]).areas(side);
                f.render_widget(Paragraph::new(stats.lines), values);
                bars
            } else {
                let [bars, rest] = Layout::vertical([Length(2), Fill(1)]).areas(body);
                body = rest;
                bars
            };
            gameplay::draw_meters(f, bars, t, hp, pool);
        }
        if body.height > 1 && p.lines.len() < usize::from(body.height) {
            body.y += 1;
            body.height -= 1;
        }
        gameplay::reading(f, body, p.lines, &self.profile_scroll[self.profile_tab], t);
        true
    }
    pub(super) fn region(&self, _area: Rect, _index: usize, _label: &str) {
        #[cfg(target_arch = "wasm32")]
        self.regions
            .borrow_mut()
            .push((_area, _index, _label.to_owned()));
    }
}
