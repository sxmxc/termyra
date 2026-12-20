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
