//! Staff input is separate from ordinary drafts, command history and device settings.
use super::*;
use protocol::social::{Role, StaffRequest};
use std::cell::Cell;

const MOD: &[&str] = &[
    "reports",
    "report",
    "restrictions",
    "history",
    "warn",
    "silence",
    "unsilence",
    "ban",
    "unban",
    "resolve",
    "dismiss",
];
const ADMIN: &[&str] = &[
    "admin login",
    "admin logout",
    "admin status",
    "announce",
    "shutdown",
    "shutdown cancel",
    "drain",
    "enable",
    "kick",
];

#[derive(Clone, Default)]
pub(super) struct Panel {
    pub admin: bool,
    pub index: usize,
    pub login: bool,
    pub edit: Option<String>,
    pub value: String,
    pub confirm: bool,
    pub output: String,
    pub scroll: Cell<usize>,
    pub target: Option<String>,
}
pub(super) fn command(line: &str) -> bool {
    line.trim_start_matches('/')
        .split_whitespace()
        .next()
        .is_some_and(|verb| {
            MOD.iter()
                .chain(ADMIN)
                .any(|op| op.split_whitespace().next() == Some(verb))
        })
}
impl Panel {
    pub fn accepts(&self, value: &str) -> bool {
        if self.login {
            value.chars().count() <= 128
        } else {
            value.len() <= 300
        }
    }
    pub fn items(&self) -> &'static [&'static str] {
        if self.admin { ADMIN } else { MOD }
    }
    pub fn usage(&self) -> &'static str {
        match self.edit.as_deref() {
            Some("report") => "Report number",
            Some("resolve" | "dismiss") => "Report number and reason",
            Some("ban" | "silence") => "@user or #report, duration (24h or indefinite), reason",
            Some("shutdown") => "Duration and reason, e.g. 15m Maintenance",
            Some("announce") => "Message to the realm",
            _ => "@username, quoted character or #report followed by a reason",
        }
    }
}
impl social::Social {
    pub fn open_staff(&mut self, admin: bool, target: Option<String>) {
        if self.role == Role::Player || admin && self.role != Role::Administrator {
            return;
        }
        self.panel = Some(Panel {
            admin,
            target,
            ..Default::default()
        });
    }
    pub fn staff_command(&mut self, line: &str) -> Action {
        let op = line.trim_start_matches('/').trim();
        let admin = ADMIN
            .iter()
            .any(|&s| op == s || op.strip_prefix(s).is_some_and(|r| r.starts_with(' ')));
        if self.role == Role::Player || admin && self.role != Role::Administrator {
            return Action::Stay;
        }
        let mut panel = Panel {
            admin,
            ..Default::default()
        };
        if op == "admin login" {
            panel.login = true;
        } else if matches!(
            op,
            "admin logout" | "admin status" | "reports" | "history" | "restrictions"
        ) || op.starts_with("report ")
        {
            panel.output = "Requesting…".into();
            self.panel = Some(panel);
            return Action::Staff(StaffRequest::Command { line: op.into() });
        } else if !op.starts_with("admin ") {
            let (verb, args) = if op == "shutdown cancel" {
                (op, "")
            } else {
                op.split_once(' ').unwrap_or((op, ""))
            };
            panel.edit = Some(verb.into());
            panel.value = args.into();
            panel.confirm = true;
        } else {
            return Action::Stay;
        }
        self.panel = Some(panel);
        Action::Stay
    }
    pub fn staff_input(&mut self, key: KeyCode) -> Action {
        use KeyCode::*;
        let Some(p) = self.panel.as_mut() else {
            return Action::Stay;
        };
        if key == Esc {
            if p.confirm {
                p.confirm = false;
            } else if p.login || p.edit.is_some() || !p.output.is_empty() {
                *p = Panel {
                    admin: p.admin,
                    ..Default::default()
                };
            } else {
                self.panel = None;
            }
            return Action::Stay;
        }
        if !p.output.is_empty() {
            selection::scroll(key, &p.scroll);
            return Action::Stay;
        }
        if p.login || p.edit.is_some() {
            match key {
                Enter if p.login => {
                    let credential = std::mem::take(&mut p.value);
                    p.login = false;
                    p.output = "Verifying…".into();
                    return Action::Staff(StaffRequest::Login { credential });
                }
                Enter => {
                    let line = format!(
                        "{} {}",
                        p.edit.as_deref().unwrap_or_default(),
                        p.value.trim()
                    )
                    .trim()
                    .to_owned();
                    if p.confirm || p.edit.as_deref() == Some("report") {
                        p.edit = None;
                        p.confirm = false;
                        p.value.clear();
                        p.output = "Requesting…".into();
                        return Action::Staff(StaffRequest::Command { line });
                    }
                    p.confirm = true;
                }
                _ if p.confirm => {}
                Char(c) if !c.is_control() => {
                    p.value.push(c);
                    if !p.accepts(&p.value) {
                        p.value.pop();
                    }
                }
                Backspace => {
                    p.value.pop();
                }
                _ => {}
            }
        } else if key == Enter {
            let op = p.items()[p.index];
            if matches!(
                op,
                "admin login"
                    | "admin logout"
                    | "admin status"
                    | "reports"
                    | "restrictions"
                    | "history"
                    | "shutdown cancel"
                    | "drain"
                    | "enable"
            ) {
                return self.staff_command(op);
            }
            p.edit = Some(op.into());
            if matches!(
                op,
                "warn" | "silence" | "ban" | "unban" | "unsilence" | "kick"
            ) && let Some(name) = &p.target
            {
                p.value = format!("@{name} ");
            }
        } else {
            let len = p.items().len();
            selection::navigate(key, &mut p.index, len);
        }
        Action::Stay
    }
}

#[test]
fn elevation_does_not_reuse_or_store_chat() {
    use KeyCode::*;
    let mut chat = social::Social::default();
    chat.staff_command("/admin login");
    assert!(chat.panel.is_none());
    chat.role = Role::Administrator;
    chat.staff_command("/admin login forbidden");
    assert!(chat.panel.is_none());
    chat.staff_command("/admin login");
    for c in "quit stays input".chars() {
        chat.staff_input(Char(c));
    }
    assert!(
        matches!(chat.staff_input(Enter),Action::Staff(StaffRequest::Login{credential}) if credential=="quit stays input")
    );
    assert!(chat.panel.as_ref().unwrap().value.is_empty());
    assert!(chat.histories.is_empty());
    chat.staff_input(Esc);
    chat.staff_command("/shutdown 15m maintenance");
    assert!(chat.panel.as_ref().unwrap().confirm);
    chat.staff_input(Esc);
    assert!(!chat.panel.as_ref().unwrap().confirm);
    chat.staff_input(Esc);
    assert!(chat.panel.as_ref().unwrap().value.is_empty());
}
