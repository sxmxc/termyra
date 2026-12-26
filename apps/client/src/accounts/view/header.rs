use super::*;

impl Form {
    pub(super) fn header(&self, title: &str, width: usize, t: &Theme) -> Line<'static> {
        let realm = self.inside.and_then(|i| self.list.as_ref()?.get(i));
        let battle;
        let context = if let Some(r) = &self.roster
            && r.live.is_some()
        {
            battle = format!(
                "{} / {}",
                realm.map_or("", |v| &v.name),
                if matches!(r.mode, crate::accounts::roster::Mode::List) {
                    "Inspection"
                } else {
                    "Character sheet"
                }
            );
            &battle
        } else if let Some(super::super::roster::Mode::Play(p)) =
            self.roster.as_ref().map(|r| &r.mode)
            && p.combat().is_some()
        {
            battle = match &p.scene.state {
                protocol::play::PlayState::Combat(_) => {
                    format!("{} / {}", p.scene.description, p.scene.location)
                }
                protocol::play::PlayState::Expedition { exploration, .. } => {
                    format!("{} / {}", exploration.dungeon, p.scene.location)
                }
                _ => p.scene.location.clone(),
            };
            &battle
        } else if let Some(entry) = realm {
            &entry.name
        } else if self.directory_open() {
            "Realms"
        } else if self.account {
            "Account"
        } else if self.screen == Screen::Menu {
            ""
        } else {
            "Account"
        };
        let (state, color) = match (realm, self.online) {
            (Some(_), _) => ("* Realm online", t.success),
            _ if self.directory_stale => ("Realm disconnected", t.warning),
            (_, Some(true)) => ("* Account online", t.success),
            (_, Some(false)) => ("Account offline", t.danger),
            (_, None) => ("", t.muted),
        };
        let population;
        let state = if let Some(super::super::roster::Mode::Play(p)) =
            self.roster.as_ref().map(|r| &r.mode)
            && let Some(n) = p.social.online
        {
            population = format!("* {n} online");
            &population
        } else {
            state
        };
        let mut identity = self
            .username
            .as_ref()
            .map(|name| format!("@{name}  "))
            .unwrap_or_default();
        let branded =
            title == "Termyra" && (self.abbreviation == "T" || self.abbreviation.is_empty());
        let title = if branded { "TERMYRA" } else { title };
        let mut prefix = if branded || self.abbreviation.is_empty() {
            String::new()
        } else {
            format!("{} / ", self.abbreviation)
        };
        let mut suffix = if context.is_empty() {
            String::new()
        } else {
            format!(" / {context}")
        };
        let available = width.saturating_sub(state.len() + 2);
        if prefix.len() + title.len() + suffix.len() + identity.len() > available {
            prefix.clear()
        }
        if title.len() + suffix.len() + identity.len() > available {
            suffix.clear()
        }
        if title.len() + identity.len() > available {
            identity.clear()
        }
        // Labels are bounded printable ASCII. Preserve the full realm in the workspace.
        let label = if title.len() > available {
            format!("{}...", &title[..available - 3])
        } else {
            title.to_owned()
        };
        let gap = width - prefix.len() - label.len() - suffix.len() - identity.len() - state.len();
        Line::from(vec![
            Span::styled(prefix, t.title),
            Span::styled(label, t.title),
            Span::styled(suffix, t.muted),
            Span::styled(format!("{:gap$}{identity}", ""), t.muted),
            Span::styled(state.to_owned(), color),
        ])
    }
}
