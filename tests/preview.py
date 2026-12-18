"""Render development fixtures through the two shipping client backends."""

import argparse
import json
import os
import shutil
import subprocess
import tempfile
import threading
from contextlib import contextmanager
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

STATES = "title login realms roster class attributes tavern board rest exploration combat abilities presence actions whisper chat empty prepare identity review sheet items pact register class-training class-equipment class-progression sheet-attributes sheet-skills sheet-equipment review-training explore-entry explore-hidden explore-secret explore-map explore-success explore-failure explore-hazard explore-treasure explore-back explore-complete explore-ambiguous explore-chat".split()
SIZES = {"explore-map-wide": ("explore-map", (132, 40), (125, 36)),
         "explore-success-compact": ("explore-success", (100, 30), (80, 24))}
OUT = Path("artifacts/review")
REF = Path("docs/design/gameplay/references/termyra")
BIN = "target/debug/termyra" + (".exe" if os.name == "nt" else "")


class Static(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


@contextmanager
def browser_site():
    with tempfile.TemporaryDirectory(prefix="termyra-preview-") as tmp:
        site = Path(tmp, "site")
        subprocess.run(
            ["node", "scripts/web.mjs", "preview"],
            check=True,
            env=dict(os.environ, TERMYRA_PREVIEW_DIR=str(site)),
        )
        public = Path("apps/web/public")
        shutil.copy(public / "index.html", site)
        shutil.copy(public / "screen.css", site / "assets")
        shutil.copy(public / "platform.js", site / "assets")
        with ThreadingHTTPServer(
            ("127.0.0.1", 0), partial(Static, directory=site)
        ) as http:
            thread = threading.Thread(target=http.serve_forever, daemon=True)
            thread.start()
            try:
                yield f"http://127.0.0.1:{http.server_port}/?"
            finally:
                http.shutdown()
                thread.join()


def check(scene, rows, width, height, reference):
    assert len(rows) == height and all(len(row) <= width for row in rows), (scene, rows)
    assert "TERMYRA" in rows[0] and "[" in "".join(rows[-4:]), (scene, rows)
    assert "More room needed" not in "".join(rows)
    text = "\n".join(rows)
    markers = {
        "tavern": ["ADVENTURERS", "SERVICES", "Free / 8h"],
        "pact": ["Pact charges"],
        "board": ["EXPEDITIONS", "READINESS", "CONTRACT"],
        "class": ["Glass Comet"],
        "class-training": ["[Training]", "Training options"],
        "class-equipment": ["[Equipment]", "Mage Dirk"],
        "class-progression": ["[Progression]", "Elementalist"],
        "review-training": ["[Training]", "Arcana"],
        "sheet": ["[Overview]", "Armor class", "Experience", "Tonics"],
        "sheet-attributes": ["[Attributes]", "Stat Base Add Total Mod Cost"],
        "sheet-skills": ["[Skills]", "Investigation"],
        "sheet-equipment": ["[Equipment]", "Ash Staff"],
        "prepare": ["PREPARE EXPEDITION", "EXPEDITIONS", "[D] Depart"],
        "combat": ["ACTIONS", "COMBAT LOG", "DETAIL"],
        "attributes": ["Base", "Total", "Cost", "points remaining"],
        "empty": ["No active characters."],
        "roster": ["Armor class", "HP", "Mana"],
    }
    for label in markers.get(scene, []):
        assert label in text, (scene, label, rows)
    if scene.startswith("sheet") or scene in ("tavern", "pact", "combat", "roster", "board"):
        hp = next(i for i, line in enumerate(rows) if "HP" in line and "6/8" in line)
        assert "4/8" in rows[hp + 1], (scene, rows)
    if reference:
        spec = json.loads((REF / "cells" / (reference.stem + ".json")).read_text())[
            "text"
        ]
        assert (len(spec), len(spec[0])) == (height, width)
        # Compare panel starts with the approved grid, retaining blank rows.
        if scene in (
            "tavern",
            "presence",
            "combat",
            "exploration",
            "class",
            "attributes",
            "roster",
            "realms",
        ):
            expected = [
                (x, y)
                for y, line in enumerate(spec)
                for x in range(width - 2)
                if line[x : x + 2] in ("+-", "┌─")
            ]
            actual = [
                (x, y)
                for y, line in enumerate(rows)
                for x, c in enumerate(line)
                if c == "┌" or (c == "+" and line[x + 1 : x + 2] in (" ", "-"))
            ]
            if scene in ("tavern", "presence"):
                assert all(
                    any(abs(x - a) <= 1 and abs(y - b) <= 1 for x, y in actual)
                    for a, b in expected
                ), (scene, expected, actual)
            assert len(actual) >= 2 and any(
                abs(x - a) < 5 and abs(y - b) < 4
                for x, y in actual
                for a, b in expected
            ), (scene, expected, actual)
        if scene in ("rest", "abilities", "actions", "chat"):
            assert any(
                any(c in line[width // 8 : width // 2] for c in "┌+")
                for line in rows[2 : height // 2]
            ), scene


def capture(states, size):
    import pyte
    from playwright.sync_api import sync_playwright
    from support.gallery import terminal_html

    if OUT.parent.is_symlink() or OUT.is_symlink():
        raise ValueError("Refusing symlinked review directory")
    OUT.mkdir(parents=True, exist_ok=True)
    with browser_site() as url, sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page()
        for label in [*states, *(SIZES if states == STATES else [])]:
            scene, native, web = SIZES.get(label, (label, (80, 24), (112, 30)))
            for platform, default in [("native", native), ("ratzilla", web)]:
                w, h = size or default
                file = OUT / f"{platform}-{label}.png"
                if file.is_symlink():
                    raise ValueError(file)
                if platform == "native":
                    screen = pyte.Screen(w, h)
                    env = dict(
                        os.environ,
                        TERMYRA_COLOR="truecolor",
                        TERMYRA_THEME="termyra",
                        TERMYRA_ASCII="1",
                        NO_COLOR="",
                        TERM="xterm-256color",
                    )
                    pyte.ByteStream(screen).feed(
                        subprocess.check_output(
                            [BIN, "--preview", scene, str(w), str(h)], env=env
                        )
                    )
                    rows = screen.display
                    if size is None and scene in ("title", "class", "roster", "board"):
                        # The class list and the active profile tab each own a highlight.
                        end = w
                        if scene == "class":
                            heading = next(line for line in rows if "Choose Class" in line)
                            end = heading.index("+", heading.index("Choose Class"))
                            assert any("[Overview]" in line[end:] for line in rows)
                        selected = [
                            (x, y)
                            for y in range(h)
                            for x in range(end)
                            if screen.buffer[y][x].bg == "155571"
                        ]
                        assert (
                            len(selected) >= 12 and len({y for x, y in selected}) == 1
                        ), (scene, selected)
                        assert screen.buffer[0][0].bg == "192d41"

                    page.set_viewport_size({"width": w * 10, "height": h * 20})
                    page.goto("about:blank")
                    page.set_content(terminal_html(screen))
                    page.add_style_tag(
                        content="body,pre{margin:0}pre{font:16px/20px 'DejaVu Sans Mono',monospace!important;letter-spacing:0}"
                    )
                else:
                    page.set_viewport_size(
                        {"width": w * 10 + 10, "height": h * 19 + 19}
                    )
                    page.goto(url + scene)
                    page.wait_for_function("window.grid !== undefined", timeout=6000)
                    rows = page.evaluate("window.grid")
                page.screenshot(path=file)
                if not size or size == default:
                    check(scene, rows, w, h, reference(scene, platform))
            print(scene, flush=True)
        browser.close()
    review_index()


def review_index():
    index = OUT / "index.html"
    if index.is_symlink():
        raise ValueError(index)
    html = [
        '<!doctype html><meta charset="utf-8"><title>Termyra review</title><style>body{background:#0c1521;color:#e3edf7;font:16px system-ui;margin:3%}section{display:flex;gap:1%}a{width:49%;color:#6be9e6}img{display:block;width:100%;margin-top:8px}</style><h1>Termyra · Scene comparison</h1>Deterministic fixtures · Native ASCII and Ratzilla Canvas · Select an image for full size.'
    ]
    for scene in [*STATES, *SIZES]:
        for platform in ["native", "ratzilla"]:
            file = OUT / f"{platform}-{scene}.png"
            if not file.exists():
                continue
            html.append(f"<h2>{scene.title()} · {platform}</h2><section>")
            ref = reference(scene, platform)
            for label, path in [("Approved", ref), ("Rendered", file)]:
                if path:
                    src = Path(os.path.relpath(path, OUT)).as_posix()
                    html.append(
                        f'<a href="{src}">{label}<img alt="{label} {scene}" src="{src}"></a>'
                    )
            html.append("</section>")
    journey = OUT / "journey"
    if journey.is_dir():
        from html import escape

        html.append("<h2>Integrated journey</h2>")
        for file in sorted(journey.iterdir()):
            if file.suffix in (".png", ".html"):
                name = escape(file.name)
                html.append(f'<a href="journey/{name}">{name}</a><br>')
    index.write_text("\n".join(html))
    print(index.resolve().as_uri())


def reference(scene, platform):
    if scene in SIZES:
        return None
    n = STATES.index(scene) + 1
    if n <= 16:
        (ref,) = (REF / "ref").glob(f"{platform}-{n:02}-*.png")
        return ref


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["preview", "capture", "review"])
    parser.add_argument("scene", nargs="?", choices=STATES)
    parser.add_argument("options", nargs="?", default="")
    args = parser.parse_args()
    if (args.command == "review") != (args.scene is None):
        parser.error("Select one scene for preview or capture")
    options = args.options.split()
    if args.command == "preview" and options == ["browser"]:
        with browser_site() as url:
            print(url + args.scene, flush=True)
            try:
                threading.Event().wait()
            except KeyboardInterrupt:
                pass
        return
    size = None
    if options:
        if (
            args.command != "capture"
            or len(options) != 2
            or not all(x.isdecimal() for x in options)
        ):
            parser.error("Use preview SCENE [browser] or capture SCENE [WIDTH HEIGHT]")
        size = tuple(map(int, options))
        if not (32 <= size[0] <= 240 and 14 <= size[1] <= 100):
            parser.error("Use 32–240 columns and 14–100 rows")
    subprocess.run(
        [
            "cargo",
            "build",
            "-q",
            "--locked",
            "-p",
            "cli",
            "--bin",
            "termyra",
            "--features",
            "preview",
        ],
        check=True,
    )
    if args.command == "preview":
        subprocess.run([BIN, "--preview", args.scene], check=True)
    else:
        capture([args.scene] if args.scene else STATES, size)


if __name__ == "__main__":
    main()
