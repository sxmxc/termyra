//! Device preferences. The editor owns a draft until Apply.
use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Palette {
    #[cfg_attr(not(target_arch = "wasm32"), default)]
    Terminal,
    #[cfg_attr(target_arch = "wasm32", default)]
    Termyra,
    Monochrome,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorDepth {
    #[default]
    Auto,
    Ansi,
    #[serde(rename = "256")]
    Indexed,
    TrueColor,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    #[default]
    Auto,
    On,
    Off,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Speed {
    Relaxed,
    #[default]
    Normal,
    Fast,
    Instant,
}
impl Speed {
    pub fn delay(self) -> u32 {
        match self {
            Self::Relaxed => 900,
            Self::Normal => 550,
            Self::Fast => 250,
            Self::Instant => 0,
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Detail {
    #[default]
    Compact,
    Detailed,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum Names {
    #[default]
    Character,
    Username,
    Both,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub artwork: bool,
    pub names: Names,
    pub short: bool,
    #[serde(skip)]
    pub participation: Option<protocol::social::Participation>,
    pub theme: Palette,
    pub color_depth: ColorDepth,
    pub reduced_motion: Motion,
    pub event_speed: Speed,
    pub detailed_rolls: bool,
    pub combat_detail: Detail,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            artwork: true,
            names: Names::Character,
            short: false,
            participation: None,
            theme: Palette::default(),
            color_depth: ColorDepth::Auto,
            reduced_motion: Motion::Auto,
            event_speed: Speed::Normal,
            detailed_rolls: true,
            combat_detail: Detail::Compact,
        }
    }
}
#[derive(Default)]
pub struct Preferences {
    pub saved: Settings,
    pub draft: Option<Settings>,
    pub row: usize,
    pub warning: &'static str,
}
impl Preferences {
    pub fn load() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let raw = crate::preferences::load_settings();
        #[cfg(target_arch = "wasm32")]
        let raw = web::load_settings().map_err(|_| ());
        match raw {
            Ok(None) => Self::default(),
            Ok(Some(s)) => match serde_json::from_str(&s) {
                Ok(saved) => Self {
                    saved,
                    ..Self::default()
                },
                Err(_) => Self {
                    warning: "Invalid settings preserved. Changes are temporary.",
                    ..Self::default()
                },
            },
            Err(_) => Self {
                warning: "Storage unavailable. Changes are temporary.",
                ..Self::default()
            },
        }
    }
    fn apply(&mut self, s: Settings) {
        self.saved = s;
        if self.warning.is_empty() {
            #[cfg(not(target_arch = "wasm32"))]
            let save = crate::preferences::save_settings;
            #[cfg(target_arch = "wasm32")]
            let save = web::save_settings;
            if !serde_json::to_string_pretty(&s).is_ok_and(|value| save(&value)) {
                self.warning = "Could not save. Changes are temporary.";
            }
        }
    }
}
impl Settings {
    pub fn effective(mut self) -> Self {
        if cfg!(target_arch = "wasm32") {
            if self.theme == Palette::Terminal {
                self.theme = Palette::Termyra
            }
            return self;
        }
        match env::var("TERMYRA_THEME").as_deref() {
            Ok("terminal") => self.theme = Palette::Terminal,
            Ok("termyra") => self.theme = Palette::Termyra,
            Ok("monochrome") => self.theme = Palette::Monochrome,
            _ => {}
        }
        match env::var("TERMYRA_COLOR").as_deref() {
            Ok("ansi") => self.color_depth = ColorDepth::Ansi,
            Ok("256") => self.color_depth = ColorDepth::Indexed,
            Ok("truecolor") => self.color_depth = ColorDepth::TrueColor,
            Ok("mono") => self.theme = Palette::Monochrome,
            _ => {}
        }
        if env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty()) {
            self.theme = Palette::Monochrome
        }
        if env::var_os("TERMYRA_REDUCED_MOTION").is_some() {
            self.reduced_motion = Motion::On
        }
        self
    }
    pub fn rows(self) -> Vec<(&'static str, String, &'static str)> {
        let mut rows = vec![(
            "Theme",
            format!("{:?}", self.theme),
            "Choose the colors and background.",
        )];
        if !cfg!(target_arch = "wasm32") {
            rows.push((
                "Color depth",
                match self.color_depth {
                    ColorDepth::Auto => "Auto",
                    ColorDepth::Ansi => "ANSI",
                    ColorDepth::Indexed => "256 colors",
                    ColorDepth::TrueColor => "True color",
                }
                .into(),
                "Auto detects terminal colors.",
            ));
        }
        rows.extend([
            (
                "Reduced motion",
                format!("{:?}", self.reduced_motion),
                "Still menu and fewer highlights.",
            ),
            (
                "Event speed",
                format!("{:?}", self.event_speed),
                "Set the pause between actions.",
            ),
            (
                "Detailed rolls",
                if self.detailed_rolls { "On" } else { "Off" }.into(),
                "Show dice and modifiers in play.",
            ),
            (
                "Effect timers",
                if self.combat_detail == Detail::Detailed {
                    "On"
                } else {
                    "Off"
                }
                .into(),
                "Show effect durations in the combat log.",
            ),
            (
                "Artwork",
                if self.artwork { "On" } else { "Off" }.into(),
                "Show illustrations when space permits.",
            ),
        ]);
        rows.push((
            "Display players as",
            format!("{:?}", self.names),
            "Only affects social names.",
        ));
        rows.push((
            "Character name format",
            if self.short { "Short" } else { "Full" }.into(),
            "Inspect a player for their full name.",
        ));
        if let Some(s) = self.participation {
            for (name, on) in [
                ("Social participation", s.enabled),
                ("Realm chat", s.realm),
                ("Whispers", s.whispers),
            ] {
                rows.push((
                    name,
                    if on { "Enabled" } else { "Disabled" }.into(),
                    "Applies to all your characters in this realm.",
                ));
            }
            rows.push((
                "Blocked players",
                "Manage".into(),
                "Enter to review blocked identities and unblock.",
            ));
        }
        let effective = self.effective();
        if effective.theme != self.theme {
            rows[0].2 = "Theme overridden by environment."
        }
        if effective.color_depth != self.color_depth {
            rows[1].2 = "Color overridden by environment."
        }
        if effective.reduced_motion != self.reduced_motion {
            rows[2].2 = "Motion overridden by environment."
        }
        rows
    }
    fn change(&mut self, row: usize, right: bool) {
        fn cycle<T: PartialEq + Copy>(v: &mut T, values: &[T], right: bool) {
            let i = values.iter().position(|x| x == v).unwrap_or_default();
            *v = values[(i + if right { 1 } else { values.len() - 1 }) % values.len()];
        }
        match row + usize::from(cfg!(target_arch = "wasm32") && row > 0) {
            0 => cycle(
                &mut self.theme,
                if cfg!(target_arch = "wasm32") {
                    &[Palette::Termyra, Palette::Monochrome]
                } else {
                    &[Palette::Terminal, Palette::Termyra, Palette::Monochrome]
                },
                right,
            ),
            1 => cycle(
                &mut self.color_depth,
                &[
                    ColorDepth::Auto,
                    ColorDepth::Ansi,
                    ColorDepth::Indexed,
                    ColorDepth::TrueColor,
                ],
                right,
            ),
            2 => cycle(
                &mut self.reduced_motion,
                &[Motion::Auto, Motion::On, Motion::Off],
                right,
            ),
            3 => cycle(
                &mut self.event_speed,
                &[Speed::Relaxed, Speed::Normal, Speed::Fast, Speed::Instant],
                right,
            ),
            4 => self.detailed_rolls = !self.detailed_rolls,
            7 => cycle(
                &mut self.names,
                &[Names::Character, Names::Username, Names::Both],
                right,
            ),
            8 => self.short = !self.short,
            9..=11 => {
                if let Some(s) = &mut self.participation {
                    match row {
                        9 => s.enabled = !s.enabled,
                        10 => s.realm = !s.realm,
                        _ => s.whispers = !s.whispers,
                    }
                }
            }
            12 => {}
            6 => self.artwork = !self.artwork,
            _ => cycle(
                &mut self.combat_detail,
                &[Detail::Compact, Detail::Detailed],
                right,
            ),
        }
    }
}
impl Form {
    pub fn settings_input(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        let participation = self.play_mut().and_then(|p| p.social.participation);
        let prefs = &mut self.preferences;
        let Some(mut draft) = prefs.draft else {
            let selected = self.screen == Screen::Menu && key == Enter && self.field == 2;
            if selected
                || matches!(key, Char('p' | 'P'))
                    && (self.screen == Screen::Menu
                        || self.account
                        || matches!(self.roster.as_ref(),Some(roster::Roster{mode:roster::Mode::Play(p),live:None,..}) if p.mode==play::ScreenMode::Menu || p.playback.is_some() && p.social.focus==social::Focus::Game && p.battle.popup.is_none()))
            {
                prefs.draft = Some(Settings {
                    participation,
                    ..prefs.saved
                });
                prefs.row = prefs
                    .row
                    .min(prefs.draft.unwrap_or_default().rows().len() - 1);
                return true;
            }
            return false;
        };
        match key {
            Esc => {
                prefs.draft = None;
                return true;
            }
            Enter => {
                draft.participation = None;
                prefs.apply(draft);
                prefs.draft = None;
                if !prefs.warning.is_empty() {
                    self.status = prefs.warning
                }
                self.sync_settings(false);
                return true;
            }
            Char('r' | 'R') => {
                draft = Settings {
                    participation: participation.map(|_| Default::default()),
                    ..Default::default()
                }
            }
            Right | Left => draft.change(prefs.row, key == Right),
            _ => {
                navigation::navigate(key, &mut prefs.row, draft.rows().len());
            }
        }
        prefs.draft = Some(draft);
        true
    }
    pub fn sync_settings(&mut self, system_motion: bool) -> u32 {
        if self.preferences.draft.is_some() || self.info.is_some() {
            return 0;
        }
        let settings = self.preferences.saved.effective();
        let leveling = self
            .roster
            .as_ref()
            .and_then(|r| r.live.as_ref())
            .is_some_and(|l| l.can_advance() && !l.automatic() || !l.summary.is_empty());
        let Some(p) = self.play_mut() else { return 0 };
        p.revealing = (leveling || p.announcement.is_some() && p.playback.is_none())
            && p.reveal < p.reveal_end();
        p.settings = settings;
        p.reduced = settings.reduced_motion == Motion::On
            || settings.reduced_motion == Motion::Auto && system_motion;
        if p.reduced || settings.event_speed == Speed::Instant {
            p.reading.revealed = 2;
            p.reveal = p.reveal_end();
            p.revealing = false;
        }
        if settings.event_speed == Speed::Instant {
            p.finish()
        }
        p.delay()
    }
}
