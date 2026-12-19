use super::KeyCode;

pub(super) const ATTRS: [&str; 6] = ["STR", "DEX", "CON", "INT", "WIS", "CHA"];

pub(super) fn navigate(key: KeyCode, current: &mut usize, count: usize) -> bool {
    *current = match key {
        KeyCode::BackTab | KeyCode::Up | KeyCode::Left => (*current + count - 1) % count,
        KeyCode::Tab | KeyCode::Down | KeyCode::Right => (*current + 1) % count,
        KeyCode::Home | KeyCode::PageUp => 0,
        KeyCode::End | KeyCode::PageDown => count - 1,
        _ => return false,
    };
    true
}

pub(super) fn scroll(key: KeyCode, offset: &std::cell::Cell<usize>) -> bool {
    let page = match key {
        KeyCode::PageDown => offset.get().saturating_add(3),
        KeyCode::PageUp => offset.get().saturating_sub(3),
        _ => {
            offset.set(0);
            return false;
        }
    };
    offset.set(page);
    true
}
