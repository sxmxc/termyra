//! Fixed cardinal cells. A viewport follows the inspected room only when the
//! discovered extent would clip. Fog endpoints never participate in routing.
use super::*;
use protocol::play::{Exploration, Link};
use ratatui::{buffer::Buffer, widgets::Widget};
type Point = [i16; 2];

pub(super) struct Chart<'a> {
    pub seen: &'a [Point],
    pub facts: &'a Exploration,
    pub selected: Option<usize>,
    pub theme: &'a Theme,
}
impl Chart<'_> {
    fn focus(&self) -> Point {
        self.selected
            .and_then(|i| self.seen.get(i))
            .copied()
            .unwrap_or_default()
    }
    fn route(&self) -> String {
        let mut queue = vec![([0, 0], String::new())];
        let mut i = 0;
        while i < queue.len() {
            let (at, path) = queue[i].clone();
            if self.facts.markers.contains(&(at, 'E')) {
                return if path.is_empty() { "Here".into() } else { path };
            }
            for &(a, b, kind) in &self.facts.links {
                let next = if at == a {
                    b
                } else if at == b {
                    a
                } else {
                    continue;
                };
                if matches!(kind, Link::Locked | Link::Closed)
                    || !self.seen.contains(&next)
                    || queue.iter().any(|(p, _)| *p == next)
                {
                    continue;
                }
                let dir = match [next[0] - at[0], next[1] - at[1]] {
                    [0, -1] => 'N',
                    [0, 1] => 'S',
                    [1, 0] => 'E',
                    _ => 'W',
                };
                queue.push((next, format!("{path}{dir}")));
            }
            i += 1;
        }
        "No known route".into()
    }
    pub fn caption(&self) -> Vec<Line<'static>> {
        let i = self.selected.unwrap_or_default();
        let p = self.focus();
        let marker = self.facts.markers.iter().find(|m| m.0 == p).map(|m| m.1);
        let mut detail = match marker {
            Some('!') => "Trap",
            Some('$') => "Loot",
            Some('E') => "Entry",
            Some('B') => "Guardian",
            _ => "Visited",
        }
        .to_owned();
        if p == [0, 0] {
            detail.push_str(" · You")
        }
        let name = self.facts.rooms.get(i).map_or("", |(name, hint)| {
            if let Some(hint) = hint {
                detail.push_str(" · ");
                detail.push_str(hint)
            }
            name
        });
        vec![
            Line::styled(format!("[{}] {name}   {detail}", i + 1), self.theme.title),
            Line::styled(
                format!("You to entry   {}", self.route()),
                self.theme.success,
            ),
            Line::styled(
                "@ You  E Entry  o Seen  ? Fog  + Shut  : Secret  $ Loot  ! Trap  B Guardian",
                self.theme.muted,
            ),
        ]
    }
}
impl Widget for Chart<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        let t = self.theme;
        let mut points = self.seen.to_vec();
        for &(a, b, _) in &self.facts.links {
            for p in [a, b] {
                if !points.contains(&p) {
                    points.push(p)
                }
            }
        }
        let axis = |k: usize, length: u16, limit: i32| {
            let mid = i32::from(length) / 2;
            if self.selected.is_none() {
                return (2, mid);
            }
            let coords = points.iter().map(|p| i32::from(p[k]));
            let lo = coords.clone().min().unwrap_or_default();
            let hi = coords.max().unwrap_or_default();
            let step = ((i32::from(length) - 3) / (hi - lo + 1)).clamp(2, limit);
            let anchor = if step * (hi - lo) + 3 > i32::from(length) {
                i32::from(self.focus()[k]) * step
            } else {
                (lo + hi) * step / 2
            };
            // Leave space to the right of each vertical path for its name.
            let origin = if k == 0 && step >= 9 {
                (i32::from(length) - step * (hi - lo + 1)) / 2 + 1 - lo * step
            } else {
                mid - anchor
            };
            (step, origin)
        };
        let (dx, x0) = axis(0, area.width, 22);
        let (dy, y0) = axis(1, area.height, 6);
        let pos = |[x, y]: Point| (x0 + dx * i32::from(x), y0 + dy * i32::from(y));
        let mut put = |x: i32, y: i32, s: &str, width: u16, style: Style| {
            if x >= 0 && y >= 0 && x < i32::from(area.width) && y < i32::from(area.height) {
                buf.set_stringn(
                    area.x + x as u16,
                    area.y + y as u16,
                    s,
                    usize::from(width.min(area.width - x as u16)),
                    style,
                );
            }
        };
        for &(a, b, kind) in &self.facts.links {
            let (x, y) = pos(a);
            let (u, v) = pos(b);
            let n = if x == u { dy } else { dx };
            for j in 1..n {
                let (g, color) = match kind {
                    Link::Locked | Link::Closed if j == n / 2 => ("+", t.warning),
                    Link::Secret => (":", t.magic),
                    _ => (if x == u { "|" } else { "-" }, t.muted),
                };
                put(
                    x + j * (u - x).signum(),
                    y + j * (v - y).signum(),
                    g,
                    1,
                    color.into(),
                )
            }
        }
        for p in points {
            let (x, y) = pos(p);
            let index = self.seen.iter().position(|v| *v == p);
            let selected = index.is_some() && index == self.selected;
            let g = if p == [0, 0] {
                '@'
            } else if index.is_none() {
                '?'
            } else {
                self.facts
                    .markers
                    .iter()
                    .find(|m| m.0 == p)
                    .map_or('o', |m| m.1)
            };
            let color = match g {
                '@' => t.title,
                '!' => t.danger,
                '$' | 'B' => t.warning,
                'E' => t.success,
                '?' => t.muted,
                _ => t.ink,
            };
            if selected && dx >= 4 {
                put(x - 1, y, &format!("[{g}]"), 3, t.selected)
            } else {
                put(
                    x,
                    y,
                    &g.to_string(),
                    1,
                    if selected { t.selected } else { color.into() },
                )
            }
            if dx >= 9
                && let Some((name, _)) = index.and_then(|i| self.facts.rooms.get(i))
            {
                let width = (dx - 2) as usize;
                let short = if name.width() > width {
                    format!("{}.", name.chars().take(width - 1).collect::<String>())
                } else {
                    name.clone()
                };
                put(x + 1, y + 1, &short, width as u16, color.into())
            }
        }
    }
}
