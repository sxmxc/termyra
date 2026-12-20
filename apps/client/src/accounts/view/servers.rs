use super::*;
use crate::preferences::{Connection, Directory, label};

enum Mode {
    List,
    Edit {
        index: Option<usize>,
        values: [String; 3],
        field: usize,
    },
    Remove,
}
struct Picker {
    list: Directory,
    row: usize,
    mode: Mode,
    error: &'static str,
}

impl Picker {
    fn draw(&self, f: &mut ratatui::Frame<'_>) {
        let t = Theme::detect();
        let area = f.area();
        if area.width < 34 || area.height < 14 {
            f.render_widget(Paragraph::new("Enlarge to 34×14 or Esc to go back"), area);
            return;
        }
        let box_area = modal(f, area, &t, 88, 24);
        let inner = panel(f, box_area, &t, "Servers", true);
        let mut lines = vec![];
        let current = &self.list.entries[self.row];
        let width = usize::from(inner.width);
        match &self.mode {
            Mode::List => {
                let room = usize::from(inner.height) - 7;
                let start = (self.row + 1).saturating_sub(room);
                for (i, e) in self.list.entries.iter().enumerate().skip(start).take(room) {
                    let name = if i == 0 {
                        "Official Termyra"
                    } else if e.name.is_empty() {
                        "Custom"
                    } else {
                        &e.name
                    };
                    let mark = if i == 0 { "*" } else { " " };
                    lines.push(t.row(format!("{mark}{name:18.18} {}", e.server), i == self.row));
                }
                lines.push(Line::default());
                lines.push(Line::styled(
                    label(&current.server, current.ca.is_some()),
                    t.title,
                ));
                lines.push(Line::styled(
                    current
                        .ca
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default(),
                    t.muted,
                ));
                lines.push(Line::from("[Enter] Connect  [Esc] Back"));
                lines.push(Line::from("[A] Add  [E] Edit  [D] Remove"));
            }
            Mode::Remove => {
                lines.push(Line::from(format!("Remove {}?", current.server)));
                lines.push(Line::from("Saved login stays in vault."));
                lines.push(Line::from("[Y] Remove  [Esc] Cancel"));
            }
            Mode::Edit { field, values, .. } => {
                for (i, name) in ["Name (optional)", "HTTPS origin", "CA path (optional)"]
                    .iter()
                    .enumerate()
                {
                    lines.push(Line::styled(*name, t.title));
                    let v = &values[i];
                    let (text, _) = fields::window(v, v.len(), false, width - 4);
                    lines.push(t.row(
                        format!("{text}{}", if *field == i { "_" } else { "" }),
                        i == *field,
                    ));
                }
                lines.push(Line::from("[Tab] Next  [Esc] Cancel"));
                lines.push(Line::from("[Enter] Next / save on CA"));
            }
        }
        lines.push(Line::styled(self.error, t.warning));
        f.render_widget(Paragraph::new(lines), inner);
    }

    fn change(&mut self, key: KeyCode) -> Result<Option<Api>> {
        let mut next = self.list.clone();
        match &mut self.mode {
            Mode::List => match key {
                KeyCode::Up => self.row = self.row.saturating_sub(1),
                KeyCode::Down => self.row = (self.row + 1).min(self.list.entries.len() - 1),
                KeyCode::Char('a' | 'A') => {
                    self.mode = Mode::Edit {
                        index: None,
                        values: Default::default(),
                        field: 0,
                    }
                }
                KeyCode::Char('e' | 'E') if self.row != 0 => {
                    let e = &self.list.entries[self.row];
                    self.mode = Mode::Edit {
                        index: Some(self.row),
                        values: [
                            e.name.clone(),
                            e.server.clone(),
                            e.ca.as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_default(),
                        ],
                        field: 0,
                    }
                }
                KeyCode::Char('d' | 'D') if self.row != 0 => self.mode = Mode::Remove,
                KeyCode::Enter => {
                    let api = next.entries[self.row].connect()?;
                    next.selected = self.row;
                    next.save()?;
                    return Ok(Some(api));
                }
                _ => (),
            },
            Mode::Remove if matches!(key, KeyCode::Char('y' | 'Y')) => {
                next.entries.remove(self.row);
                if next.selected == self.row {
                    next.selected = 0
                } else if next.selected > self.row {
                    next.selected -= 1
                }
                next.save()?;
                self.row = next.selected;
                self.list = next;
                self.mode = Mode::List;
            }
            Mode::Remove => (),
            Mode::Edit {
                index,
                values,
                field,
            } => match key {
                KeyCode::Tab | KeyCode::Down => *field = (*field + 1) % 3,
                KeyCode::BackTab | KeyCode::Up => *field = (*field + 2) % 3,
                KeyCode::Char(c) if !c.is_control() && values[*field].len() < 1024 => {
                    values[*field].push(c)
                }
                KeyCode::Backspace => {
                    values[*field].pop();
                }
                KeyCode::Enter if *field < 2 => *field += 1,
                KeyCode::Enter => {
                    let [name, server, ca] = values;
                    let entry = Connection::new(
                        name,
                        server,
                        (!ca.is_empty()).then(|| std::path::PathBuf::from(&*ca)),
                    )?;
                    let api = entry.connect()?;
                    if let Some(i) = index {
                        next.entries.remove(*i);
                    }
                    next.select(entry)?;
                    return Ok(Some(api));
                }
                _ => (),
            },
        }
        Ok(None)
    }
}
pub(crate) async fn choose(
    term: &mut DefaultTerminal,
    input: &mut EventStream,
    origin: &str,
    error: &'static str,
) -> Result<Option<Api>> {
    let list = Directory::load()?;
    let row = list
        .entries
        .iter()
        .position(|e| e.server == origin)
        .unwrap_or(list.selected);
    let mut picker = Picker {
        list,
        row,
        mode: Mode::List,
        error,
    };
    loop {
        term.draw(|f| picker.draw(f))?;
        let Some(event) = input.next().await.transpose()? else {
            return Ok(None);
        };
        if let Event::Paste(text) = &event
            && let Mode::Edit { field, values, .. } = &mut picker.mode
            && !text.chars().any(char::is_control)
            && text.len() + values[*field].len() <= 1024
        {
            values[*field].push_str(text);
        }
        let Event::Key(k) = event else { continue };
        if k.kind != KeyEventKind::Press
            && !(k.kind == KeyEventKind::Repeat && k.code == KeyCode::Backspace)
        {
            continue;
        }
        picker.error = "";
        if k.code == KeyCode::Esc {
            if matches!(picker.mode, Mode::List) {
                return Ok(None);
            }
            picker.mode = Mode::List;
            continue;
        }
        match picker.change(k.code) {
            Ok(Some(api)) => return Ok(Some(api)),
            Ok(None) => (),
            Err(_) => picker.error = "Check name, HTTPS, CA or file permissions.",
        }
    }
}
