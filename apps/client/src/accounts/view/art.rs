//! Static terminal illustrations. Missing or malformed entries leave the text layout intact.
use super::*;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
};
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(serde::Deserialize)]
struct Cells {
    palette: Vec<(char, String, String)>,
    rows: Vec<Vec<usize>>,
}
pub(in crate::accounts) struct Art {
    palette: Vec<(char, Color, Color)>,
    rows: Vec<Vec<usize>>,
    width: u16,
    height: u16,
}
impl Art {
    fn decode(c: Cells) -> Option<Self> {
        let width = u16::try_from(c.rows.first()?.len()).ok()?;
        let height = u16::try_from(c.rows.len()).ok()?;
        if width == 0
            || c.rows.iter().any(|row| {
                row.len() != usize::from(width) || row.iter().any(|&i| i >= c.palette.len())
            })
        {
            return None;
        }
        let palette = c
            .palette
            .into_iter()
            .map(|(ch, fg, bg)| {
                if !ch.is_ascii_graphic() && ch != ' ' {
                    return None;
                }
                Some((
                    ch,
                    format!("#{fg}").parse().ok()?,
                    format!("#{bg}").parse().ok()?,
                ))
            })
            .collect::<Option<_>>()?;
        Some(Self {
            palette,
            rows: c.rows,
            width,
            height,
        })
    }
    fn all() -> &'static BTreeMap<String, Self> {
        static IMAGES: OnceLock<BTreeMap<String, Art>> = OnceLock::new();
        IMAGES.get_or_init(|| {
            serde_json::from_str::<BTreeMap<String, Cells>>(include_str!(
                "../../../assets/illustrations.json"
            ))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(k, v)| Some((k, Self::decode(v)?)))
            .collect()
        })
    }
    pub(super) fn fit(t: &Theme, key: &str, area: Rect, remaining: u16) -> Option<&'static Self> {
        if !t.artwork {
            return None;
        }
        let art = Self::all().get(key)?;
        (area.width >= art.width + remaining && area.height >= art.height).then_some(art)
    }
    pub(super) fn draw(&'static self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let area = area.centered(Length(self.width), Length(self.height));
        if area.width < self.width || area.height < self.height {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        t.illustration.set(Some((area, self)));
        let buf = f.buffer_mut();
        for (y, row) in self.rows.iter().enumerate() {
            for (x, &i) in row.iter().enumerate() {
                let (ch, fg, bg) = self.palette[i];
                let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
                cell.set_char(ch).set_fg(dusk::shade(t, fg, false));
                if matches!(t.depth, theme::Depth::Rgb | theme::Depth::Indexed) {
                    cell.set_bg(dusk::shade(t, bg, false));
                }
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub(in crate::accounts) fn decorative(
        &self,
        area: Rect,
        x: usize,
        y: usize,
        symbol: &str,
    ) -> bool {
        let Some(x) = x.checked_sub(usize::from(area.x)) else {
            return false;
        };
        let Some(y) = y.checked_sub(usize::from(area.y)) else {
            return false;
        };
        self.rows
            .get(y)
            .and_then(|row| row.get(x))
            .is_some_and(|&i| symbol.starts_with(self.palette[i].0))
    }
    pub(super) fn beside(
        f: &mut Frame<'_>,
        t: &Theme,
        key: &str,
        area: Rect,
        minimum: u16,
    ) -> Rect {
        let Some(art) = Self::fit(t, key, area, minimum + 1) else {
            return area;
        };
        let [text, picture] = Layout::horizontal([Fill(1), Length(art.width)])
            .spacing(1)
            .areas(area);
        art.draw(f, picture, t);
        text
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_production_family_and_opponent_fits() {
        for (folder, prefix, w, h) in [("families", "family", 60, 21), ("enemies", "enemy", 43, 16)]
        {
            for file in std::fs::read_dir(format!("../../content/play/{folder}")).unwrap() {
                let path = file.unwrap().path();
                if path.extension().is_none_or(|ext| ext != "json") {
                    continue;
                }
                let definitions: Vec<serde_json::Value> =
                    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
                for item in definitions {
                    let key = format!("{prefix}/{}", item["id"].as_str().unwrap());
                    let image = &Art::all()[&key];
                    assert!(image.width <= w && image.height <= h, "{key}");
                }
            }
        }
    }
    #[test]
    fn class_set_and_fallback() {
        let mut t = Theme::detect();
        let area = Rect::new(0, 0, 132, 40);
        for id in [
            "bard", "cleric", "warlock", "warrior", "mage", "druid", "paladin", "rogue", "ranger",
        ] {
            let key = format!("class/{id}");
            assert!(Art::fit(&t, &key, area, 80).is_some());
            assert!(Art::fit(&t, &key, Rect::new(0, 0, 80, 24), 80).is_none());
        }
        assert!(Art::fit(&t, "unknown", area, 0).is_none());
        t.artwork = false;
        assert!(Art::fit(&t, "tavern", area, 0).is_none());
    }
}
