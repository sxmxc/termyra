"""Preserve styled cells from a real PTY without saving raw input streams."""

from html import escape
from itertools import groupby


def terminal_html(screen, light=False):
    def color(value, fallback):
        if value == "default":
            return fallback
        if len(value) == 6 and all(c in "0123456789abcdef" for c in value):
            return "#" + value
        return {
            "yellow": "#dfb95c",
            "cyan": "#65cfdf",
            "blue": "#638ade",
            "brown": "#c29949",
            "white": "#eee",
            "green": "#76ba82",
            "red": "#ed7474",
        }.get(value, value)

    paper, ink = ("#fafafa", "#222") if light else ("#10131a", "#d5d9e0")

    def style(cell):
        fg, bg = color(cell.fg, ink), color(cell.bg, paper)
        if cell.reverse:
            fg, bg = bg, fg
        return f"color:{fg};background:{bg}" + (
            ";font-weight:bold" if cell.bold else ""
        )

    rows = []
    for y in range(screen.lines):
        cells = [screen.buffer[y][x] for x in range(screen.columns)]
        cursor = screen.cursor
        if not cursor.hidden and cursor.y == y and cursor.x < screen.columns:
            cell = cells[cursor.x]
            cells[cursor.x] = cell._replace(reverse=not cell.reverse)
        rows.append(
            "".join(
                f'<span style="{css}">{escape("".join(c.data for c in run))}</span>'
                for css, run in groupby(cells, style)
            )
        )
    return (
        f'<pre style="background:{paper};width:max-content;font:15px/1.25 monospace">'
        + "\n".join(rows)
        + "</pre>"
    )


def screenshot(page, **options):
    import os

    if os.environ["TERMYRA_CAPTURE"] == "1":
        page.screenshot(**options)


def story_index(out, transcript):
    """Combine only the test realm's non-secret gameplay frames for offline review."""
    from base64 import b64encode

    page = ["""<!doctype html><html lang="en"><meta charset="utf-8">
    <meta name="viewport" content="width=device-width,initial-scale=1">
    <title>Termyra · Workshop review</title>
    <style>
    body{margin:3vw auto;padding:0 20px;max-width:1280px;background:#080f17;color:#dae6ed;
         font:16px/1.5 system-ui,sans-serif}
    h1,h2{margin-bottom:4px}h2{font-size:1.2rem;color:#7ce4ea}
    p{margin-top:0;color:#abc1d3}figure{margin:0 0 36px;overflow:auto}
    img{display:block;max-width:100%;height:auto}pre{margin:0}
    </style><main><h1>Termyra · Workshop review</h1>
    <p>Disposable fixtures on an isolated realm. Native views reconstruct monochrome
    terminal cells. Browser views show the live canvas. No production story content.</p>"""]
    for name, title, caption in [
        ("reserve", "Reserve advancement", "Native · 112×32 · The member selector keeps the current tab."),
        ("long-dialogue", "Long conversation", "Native · 80×24 · Scroll while keeping responses available."),
        ("bank", "Long room description", "Browser · The command prompt stays available."),
        ("printer", "People", "Browser · The workshop printer after the first meeting."),
        ("native", "Workshop conversation", "Native · 80×24 · Earlier replies stay in the current session."),
        ("narrow", "Choose a response", "Browser · 360px · The selected check expands below the list."),
        ("check", "Resolve a skill check", "Browser · The same character continued from the terminal."),
        ("journal", "Review a known outcome", "Browser · Only known information appears in the journal."),
        ("departure", "Prepare an expedition", "Browser · A story listing shares the board with contracts."),
        ("company", "Company tab", "Native · Existing members and formation in the sheet."),
        ("arrival", "Arrival at the pier", "Browser · Before opening People or starting dialogue."),
        ("service", "Trade after returning", "Browser · The same person offers a merchant visit at home."),
        ("pier", "Speak in the field", "Browser · The same dialogue controls work inside an expedition."),
    ]:
        page.append(f"<h2>{title}</h2><p>{caption}</p><figure>")
        if name in ("reserve", "native", "company", "long-dialogue"):
            # Only embed the escaped, styled cells produced by terminal_html.
            cells = (out / f"{name}.html").read_text()
            page.append(cells)
        else:
            image = b64encode((out / f"{name}.png").read_bytes()).decode("ascii")
            page.append(f'<img alt="{title}" src="data:image/png;base64,{image}">')
        page.append("</figure>")
    page.append("<h2>Connected transcript</h2>")
    for action, output in transcript:
        page.append(f"<details><summary>{escape(action)}</summary><figure><pre>{escape(output)}</pre></figure></details>")
    (out / "index.html").write_text("".join(page) + "</main></html>", encoding="utf-8")
