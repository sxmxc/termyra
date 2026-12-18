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


def review_gallery(after):
    """Create a portable review from the two journeys, including offline PTY views."""
    from base64 import b64encode

    sections = []
    for name in (
        "menu",
        "desktop",
        "login",
        "keyring",
        "ashenfall",
        "realms",
        "hardcore",
        "normal",
        "roster",
        "tavern",
        "board",
        "browser-1.5",
        "browser-2",
        "rest",
        "departure",
        "crypt",
        "battle",
        "battle-narrow",
        "settled",
        "full",
        "selected",
        "race",
        "warrior",
        "custom",
        "allocation",
        "skills",
        "traits",
        "equipment",
        "identity",
        "draft",
        "zoom",
        "review",
        "permanence",
        "saved",
        "delete",
        "archive",
        "account",
        "registration",
        "verification",
        "resend",
        "recovery",
        "reset",
        "failure",
        "invalid",
        "pending",
        "expired",
        "offline",
        "compact",
        "large",
        "stacked",
        "dense",
        "scroll",
        "ansi",
        "mono",
        "light",
        "wide",
        "long",
    ):
        figures = []
        cells = after / (name + ".html")
        png = after / (name + ".png")
        if cells.exists():
            figures.append(
                f"<figure><figcaption>Native · Linux PTY via pyte</figcaption>{cells.read_text()}</figure>"
            )
        if png.exists():
            data = b64encode(png.read_bytes()).decode()
            figures.append(
                f"<figure><figcaption>Ratzilla · Chromium</figcaption>"
                f'<img alt="{name}" src="data:image/png;base64,{data}"></figure>'
            )
        if figures:
            sizes = {
                "compact": "80×24",
                "large": "120×40",
                "stacked": "38×18",
                "wide": "120×40 · indexed",
                "long": "160×50 · true color",
                "ansi": "80×24 · basic ANSI / ASCII",
                "mono": "100×30 · NO_COLOR / ASCII",
                "light": "80×24 · light / true color",
            }
            sizes.update(
                roster="Active characters",
                selected="Character selection",
                race="Creation · race",
                custom="Creation · Custom",
                identity="Creation · identity",
                draft="Draft after resize · 320 px and 38×18",
                review="Creation · final review",
                delete="Deletion confirmation",
                archive="Archive and recovery",
            )
            sizes.update(
                full="Full roster",
                warrior="Last class page · Warrior",
                allocation="Point costs and available scores",
                skills="Training choices and sources",
                traits="Incompatible traits",
                equipment="Equipment package and contents",
                zoom="Identity at 150% CSS zoom",
                permanence="Hardcore review",
                saved="Successful creation",
            )
            sizes.update(
                desktop="Main menu · desktop",
                keyring="Login without secure storage",
                ashenfall="Ashenfall · Normal",
                realms="Blackmarsh · Hardcore",
                normal="Normal realm entry",
                hardcore="Hardcore realm entry",
                dense="Nine realms",
                scroll="Last selection · 48-character name",
                failure="Connection failure",
                invalid="Rejected login",
                expired="Session expired",
            )
            sizes.update(
                {
                    "browser-1.5": "Dungeon board at 150% browser zoom",
                    "browser-2": "Dungeon board at 200% browser zoom",
                    "rest": "Recovery",
                    "crypt": "Exploration",
                    "battle": "Combat",
                    "settled": "Settlement",
                }
            )
            sections.append(f'<h2 id="{name}">{sizes.get(name, name.title())}</h2>')
            sections.append("<section>" + "".join(figures) + "</section>")
    (after / "index.html").write_text(
        """<!doctype html><html lang=en><meta charset=utf-8>
<meta name=viewport content="width=device-width,initial-scale=1"><title>Player interface review</title>
<style>body{background:#1b202c;color:#d5d9e0;font:16px monospace;margin:3vw}
h1,h2{color:#70c5e8}section{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:1rem}
figure{min-width:0;margin:0;overflow:auto}figcaption{padding:.6rem 0}img{max-width:100%}pre{margin:0;zoom:.69}figure:only-child{grid-column:1/-1}
@media(max-width:980px){section{grid-template-columns:minmax(0,1fr)}pre{zoom:.8}}
a{display:inline-block;color:#83bde8;margin-right:1.5em}
</style><h1>Player interface review</h1>
<nav><a href="#menu">Menu</a><a href="#login">Login</a><a href="#realms">Realms</a><a href="#roster">Characters</a><a href="#tavern">Tavern</a><a href="#board">Board</a><a href="#battle">Combat</a><a href="#race">Creation</a><a href="#warrior">Classes</a><a href="#identity">Identity</a><a href="#review">Review</a><a href="#delete">Management</a><a href="#registration">Registration</a><a href="#offline">Outages</a><a href="#compact">80×24</a><a href="#large">120×40</a><a href="#ansi">Terminal modes</a></nav>
<p>Browser screenshots and styled terminal buffers from live sessions. The Linux PTY runs the real client. Pyte reconstructs styled cells with illustrative terminal defaults and an ordinary monospace font. Scroll wide buffers horizontally.</p>
"""
        + "".join(sections)
        + "</html>"
    )


def screenshot(page, **options):
    import os

    if os.environ["SUD_CAPTURE"] == "1":
        page.screenshot(**options)
