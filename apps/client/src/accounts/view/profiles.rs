use super::super::{creation::Step, roster::Mode};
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
    pub(super) fn region(&self, _area: Rect, _index: usize, _label: &str) {
        #[cfg(target_arch = "wasm32")]
        self.regions
            .borrow_mut()
            .push((_area, _index, _label.to_owned()));
    }
}
