"""Render development fixtures through the two shipping client backends."""

import argparse
import json
import os
import shutil
import subprocess
import tempfile
import threading
import zipfile
from contextlib import contextmanager
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

STATES = "title login realms roster class attributes tavern board rest exploration combat abilities presence actions whisper chat empty prepare identity review sheet items pact register class-training class-equipment class-progression sheet-attributes sheet-skills sheet-equipment review-training explore-entry explore-hidden explore-secret explore-map explore-success explore-failure explore-hazard explore-treasure explore-back explore-complete explore-ambiguous explore-chat".split()
FIGHTS = [f"fight-{n:02}" for n in range(1,23)] + ["fight-four","fight-split","fight-borer","fight-chief","fight-cover","fight-elite","fight-company"]
STATES.extend(["settings","version", "sheet-fever", "sheet-initiative"])
STATES.extend(["tavern-empty", "tavern-crowd", "tavern-return"])
STATES.extend(FIGHTS)
STATES.extend("no-art purchase training-auto journal-active journal-completed journal-discoveries journal-meeting journal-people journal-long journal-bestiary".split())
STATES.extend("emblem-" + name for name in "bard cleric druid mage paladin ranger rogue warrior warlock".split())
STATES.extend("social-" + name for name in "block report review admin login shutdown notice combined username short".split())
SHEETS = [f"sheet-{n:02}" for n in range(1,17)]
STATES.extend(SHEETS)
PACKS = [f"inventory-{n:02}" for n in range(1,25)]
STATES.extend(PACKS)
COMPANY = [f"company-{n:02}" for n in range(1,41)]
STATES.extend(COMPANY)
ADVANCED = [f"company-{n}" for n in range(41,47)]
STATES.extend(ADVANCED)
FIELD = [f"company-{n}" for n in range(47,57)]
STATES.extend(FIELD)
COMPANY_LABELS = [
    "The Tin Bell", "Recruitment", "Candidate profile", "First hire", "Paid hire",
    "Reserve placement", "Company", "Reserve swap", "Formation", "Change rank",
    "Member sheet", "Allocate equipment", "Weapon comparison", "Board", "Departure",
    "Exploration", "Scout selection", "Opening turn", "Enemy target", "Cleric turn",
    "Healing", "Downed ally", "Rescue", "Recovered ally", "Victory", "Loose loot",
    "Extraction", "Settlement", "Level up", "Specialization", "Merchant",
    "Sell valuables", "Storage", "Journal", "Combat retreat", "Normal recovery",
    "Hardcore memorial", "Dismissal", "Solo departure", "Assisted search",
]
PACK_NAMES = ["The sexton's cache","Backpack","Item actions","Inspect a rare blade","Compare weapons","Equipped blade","Equipment slots","Two-handed trade","Missing proficiency","Consumable stacks","Use a supply","Materials","Drop quantity","Expedition key","Capacity reached","Resolve a name","Updated character sheet","Combat restrictions","Extract with loot","Secured at the tavern","Rescue and loss","Empty category","Compare armor","Typed exploration"]
SIZES = {"inventory-mono":("inventory-08",(80,24),None),"inventory-compact":("inventory-02",(48,20),(48,24)),"inventory-zoom":("inventory-05",None,(112,30)),"inventory-wide":("inventory-07",(100,30),(130,38)),"sheet-compact":("sheet-15",(40,16),(48,24)), "sheet-wide":("sheet-warrior",(100,30),(130,38)), "sheet-zoom":("sheet-mage",None,(112,30)), "sheet-default":("sheet-01",(80,24),None),"sheet-mono":("sheet-08",(80,24),None),"login-file":("login-file",(80,24),None),"login-consent":("login-consent",(80,24),None),"fight-default":("fight-02",(80,24),None),
         "fight-mono":("fight-04",(80,24),None),
         "fight-zoom":("fight-04",None,(112,30)),
         "fight-narrow":("fight-cover",None,(48,26)),
         "fight-wide": ("fight-04",(132,40),(125,36)),
         "fight-compact": ("fight-03",(100,30),(48,26)),"explore-map-wide": ("explore-map", (132, 40), (125, 36)),
         "explore-success-compact": ("explore-success", (100, 30), (80, 24))}
SIZES.update({
    "fever-responsive": ("sheet-fever", (100,30), (56,24)),
    "fever-zoom": ("sheet-fever", None, (112,30)),
})
for scene in ("tavern", "tavern-crowd", "company-07"):
    for size in ((80,24),(100,30),(120,40),(200,60)):
        SIZES[f"{scene}-{size[0]}x{size[1]}"] = (scene, size, size)
SIZES["people-narrow"] = ("tavern-crowd", None, (48,26))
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
    if scene == "title":
        for marker in ["[L] Log in", "[C] Create account", "[P] Settings", "Account online", "[Enter] Select"]:
            assert marker in "\n".join(rows), (marker,rows)
        assert "▀▀▀▀▀▀▀" in "".join(rows) and "▥" in "".join(rows)
        return
    if scene == "settings":
        for marker in ["SETTINGS", "Event speed", "Detailed rolls", "[Enter] Apply", "[Esc] Cancel", "[R] Restore defaults"]:
            assert marker in "\n".join(rows), (scene, marker, rows)
        return
    if scene in ("social-login", "social-review", "social-admin", "social-shutdown"):
        text = "\n".join(rows)
        assert ("MODERATION" if scene == "social-review" else "ADMINISTRATION") in rows[0]
        assert "[Esc]" in text
        if scene == "social-login":
            assert "Separate administrator credential" in text and "[Enter] Authenticate" in text
        return
    assert "TERMYRA" in rows[0] and "[" in "".join(rows[-4:]), (scene, rows)
    assert "More room needed" not in "".join(rows)
    text = "\n".join(rows)
    markers = {
        "version": ["TERMYRA / VERSION", "Revision", "Target"],
        "tavern": ["ADVENTURERS", "[Services]", "People", "Free / 8h"],
        "pact": ["Pact Charges"],
        "board": ["EXPEDITIONS", "READINESS", "CONTRACT"],
        "class": ["Glass Comet"],
        "class-training": ["[Training]", "Training options"],
        "class-equipment": ["[Equipment]", "Mage Dirk"],
        "class-progression": ["[Progression]", "Elementalist"],
        "review-training": ["[Training]", "Arcana"],
        "sheet": ["[Overview]", "Armor class", "Experience", "Supplies"],
        "sheet-attributes": ["[Attributes]", "Charisma", "SAVE"],
        "sheet-skills": ["[Skills]", "Investigation"],
        "sheet-equipment": ["[Equipment]", "Dirk"],
        "prepare": ["PREPARE EXPEDITION", "Lv 1 Low", "[D] Depart"],
        "combat": ["ENEMIES", "COMBAT LOG", "[1] Attack","[5] More"],
        "attributes": ["Base", "Total", "Cost", "points remaining"],
        "empty": ["No active characters."],
        "roster": ["Armor class", "HP", "Mana"],
    }
    if scene.startswith("tavern"):
        title = next(i for i,row in enumerate(rows) if "TAVERN" in row)
        assert "Services" in rows[title+1] and "People" in rows[title+1], rows
        if scene == "tavern-crowd":
            assert "Visitor 24" in text and "bench." in text, rows
    for label in markers.get(scene, []):
        assert label in text, (scene, label, rows)
    if scene in FIELD:
        marker = ["weighed a full bag", "spore vent", "fallen beam", "INSPECT /", "PROPOSED", "FIELD JOURNAL", "USE FORCE", "USE FORCE","Cures Fever","save"][FIELD.index(scene)]
        assert marker in text, (scene, marker, rows)
        if scene in ("company-53","company-54"):
            assert ("spore vent" if scene=="company-53" else "fallen beam") in text and "[Esc] Cancel" in text
        return
    if scene in ADVANCED:
        label = ["Strength","Shield Wall","Default","PROPOSED","Mythic","ABANDON EXPEDITION"][ADVANCED.index(scene)]
        assert label in text, (scene,label,rows)
        return
    if scene in COMPANY:
        label = ["TAVERN", "RECRUITMENT", "OTTIE QUICKREED", "Fee 0 g", "Fee 8 g",
                 "reserve", "COMPANY", "Exchange", "FORMATION", "rank", "2/5 Deployed",
                 "LOADOUT", "PROPOSED", "Fully rested" if width==80 else "READINESS", "PREPARE EXPEDITION", "Exits",
                 "CHOOSE A LEAD", "YOUR TURN", "CHOOSE TARGET", "PRAYERS", "BENEDICTION",
                 "0/14", "RESCUE", "1/14", "VICTORY", "ROOM CACHE", "RETURN TO THE TAVERN",
                 "EXTRACTED", "ADVANCEMENT", "guardian", "Orla Reed", "SELL?", "Stored",
                 "FIELD JOURNAL", "FLEE TO", "RECOVERY", "PERMANENT DEATH",
                 "Dismiss", "Solo", "assists"][COMPANY.index(scene)]
        assert label in text, (scene,label,rows)
        if scene == "company-40":
            assert "(advantage)" in text, (scene, rows)
        return
    if scene in PACKS:
        marker = ["ROOM CACHE","BACKPACK","GRAVEBOUND BLADE","INSPECT /","PROPOSED","Still at risk","EQUIPPED","Two hands","Requires bows","Rowan","USE ITEM","Iron Salvage","DROP ITEMS","BRASS KEY","PACK FULL","WHICH ITEM","Gravebound","Gear locked","RETURN TO","EXTRACTED","RECOVERED","No items","COMPARE / BODY","take gravebound"][PACKS.index(scene)]
        assert marker in text, (scene, marker, rows)
        return
    if scene=="sheet-initiative":
        assert "INITIATIVE" in text and "traits" in text,(scene,rows)
        return
    if scene=="sheet-fever":
        # The sheet underneath can repeat the remedy. Check the open panel,
        # allowing the words to wrap onto successive terminal rows.
        panel = text.split("INSPECT / FEVER", 1)[-1].split("[Esc] Back", 1)[0]
        assert "INSPECT / FEVER" in text and panel.count("Pearl")==panel.count("brine.")==1,(scene,rows)
        return
    if scene.startswith("sheet"):
        if scene in SHEETS:
            i=SHEETS.index(scene)
            tab=["Overview","Attributes","Skills","Abilities","Equipment","Traits"][(i%6 if i<12 else [3,0,2,0][i-12])]
            assert f"[{tab}]" in text and ("INSPECT /" in text)==(6<=i<12 or i==13), (scene,rows)
            marker=["Armor class","Charisma","Investigation","Brand","Dirk","Active checks +2","ARMOR CLASS","CHARISMA","INVESTIGATION","BRAND","DIRK","ACTIVE CHECKS +2","Depleted","BURN","[F] Trained","10/10"][i]
            assert marker in text,(scene,rows)
        if "INSPECT /" not in text and scene!="sheet-16":
            depleted = scene in ("sheet-13", "sheet-15")
            hp=next(i for i,line in enumerate(rows) if "HP" in line and ("3/10" if depleted else "6/10") in line)
            assert ("0/2" if depleted else "1/2") in rows[hp+1],(scene,rows)
        return
    if scene in ("tavern", "pact", "combat", "roster", "board"):
        hp = next(i for i, line in enumerate(rows) if "HP" in line and "6/8" in line)
        assert ("2/8" if scene=="combat" else "4/8") in rows[hp + 1], (scene, rows)
    if scene in FIGHTS or scene in ("combat","abilities","items","chat"):
        if scene in ("fight-cover","fight-elite","fight-company"):
            assert "COMBAT  /" in text and ("LV" in text if width >= 80 else "11 23/23" in text), (scene,rows)
        if width>=80 and height>=24:
            if scene=="fight-14":
                assert "HISTORY" in text and "Round 2" in text and "[PgUp]" in text
                return
            if scene in ("fight-16","fight-17","fight-20","fight-21"):
                assert "[1] Attack" not in text and "[L] History" in text
                for label in {"fight-16":["VICTORY","0/20","Loose"],"fight-17":["DOWNED","Successes"],"fight-20":["ESCAPED","vs DC"],"fight-21":["RECOVERY","Revived"]}[scene]:
                    assert label in text,(scene,rows)
                return
            assert ("CONDITIONS" in text if scene=="fight-19" else "COMBAT L" in text if scene in ("chat","fight-15") else "COMBAT LOG" in text) and "[1] Attack" in text, (scene,rows)
            assert ("COMPANY" if scene in ("fight-cover","fight-company") else "HERO") in rows[4] and "ORDER" in rows[12 if height==24 else 15], (scene,rows)
            expected={"fight-01":"YOUR TURN","fight-03":"SPELLBOOK","fight-04":"CHOOSE TARGET",
                      "fight-05":"COMBAT ITEMS","fight-06":"Quick spent","fight-07":"INSPECT",
                      "fight-08":"miss","fight-09":"Depleted","fight-10":"DEFEND",
                      "fight-11":"MORE","fight-12":"FLEE TO","fight-13":"Toll",
                      "fight-14":"HISTORY","fight-15":"[Realm]","fight-16":"VICTORY",
                      "fight-17":"DOWNED","fight-18":"CONTROL LOST","fight-19":"CONDITIONS",
                      "fight-20":"ESCAPED","fight-21":"RECOVERY","fight-22":"ARCANE WARD",
                      "fight-four":"Echo      1  3/4    Prepare" if width==80 else "Silk Echo","fight-split":"1/2 selected",
                      "fight-cover":"Cover","fight-elite":"Elite","fight-company":"YOUR TURN","fight-chief":"Scrapfang Chief","fight-borer":"Deep Borer"}
            if scene in expected:
                assert expected[scene] in text,(scene,rows)
        return
    if reference:
        cells = REF / "cells" / (reference.stem + ".json")
        spec = json.loads(cells.read_bytes() if cells.exists() else baseline(cells))["text"]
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
        page.on("pageerror", lambda error: print(error, flush=True))
        for label in [*states, *(SIZES if states == STATES else [])]:
            scene, native, web = SIZES.get(label, (label, (80, 24), (112, 30)))
            for platform, default in [("native", native), ("ratzilla", web)]:
                if not default:
                    continue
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
                    if scene == "title":
                        env.pop("TERMYRA_ASCII")
                    if label in ("fight-default","sheet-default","settings"):
                        env.pop("TERMYRA_THEME")
                    if label in ("fight-mono","sheet-mono","inventory-mono"):
                        env["NO_COLOR"]="1"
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
                            if screen.buffer[y][x].bg == ("085372" if scene=="title" else "155571")
                        ]
                        assert (
                            len(selected) >= 12 and len({y for x, y in selected}) == 1
                        ), (scene, selected)
                        assert screen.buffer[0][0].bg == ("131c30" if scene=="title" else "192d41")

                    page.set_viewport_size({"width": w * 10, "height": h * 20})
                    page.goto("about:blank")
                    page.set_content(terminal_html(screen))
                    page.add_style_tag(
                        content="body,pre{margin:0}pre{font:16px/20px 'DejaVu Sans Mono',monospace!important;letter-spacing:calc(10px - 1ch)}body{background:#10131a}"
                    )
                else:
                    page.set_viewport_size(
                        {"width": w * 10 + 10, "height": h * 19 + 19}
                    )
                    page.goto(url + scene)
                    page.wait_for_function("window.grid !== undefined", timeout=20000)
                    if label in ("fight-zoom","sheet-zoom","inventory-zoom","fever-zoom"):
                        page.locator("html").evaluate("el=>el.style.zoom='150%'")
                        page.wait_for_function("window.grid[0].length<100")
                    rows = page.evaluate("window.grid")
                page.screenshot(path=file, full_page=label in ("fight-zoom","sheet-zoom","inventory-zoom","fever-zoom"))
                if label in ("fight-zoom","sheet-zoom","inventory-zoom","fever-zoom"):
                    assert ("FEVER" if label=="fever-zoom" else "CHOOSE TARGET" if label=="fight-zoom" else "PROPOSED" if label=="inventory-zoom" else "Depleted") in "".join(rows)
                elif label in SIZES and label.startswith("sheet-"):
                    marker = {"sheet-wide":"Warrior", "sheet-compact":"Investigation", "sheet-default":"Armor class", "sheet-mono":"CHARISMA"}[label]
                    assert marker in "".join(rows), (label,rows)
                elif not size or size == default:
                    check(scene, rows, w, h, reference(label, platform))
            print(scene, flush=True)
        browser.close()
    review_index()


def review_index():
    index = OUT / "index.html"
    if index.is_symlink():
        raise ValueError(index)
    html = [
        '<!doctype html><meta charset="utf-8"><title>Termyra review</title><style>body{background:#0c1521;color:#e3edf7;font:16px system-ui;margin:3%}section{display:flex;gap:1%}a{width:49%;color:#6be9e6}img{display:block;width:100%;margin-top:8px}</style><h1>Termyra · Scene comparison</h1>Deterministic fixtures · Native terminal and Ratzilla Canvas · Select an image for full size.<p><a href="#field">Dynamic adventures</a> · <a href="#company">Company</a> · <a href="#combat">Jump to tactical combat</a> · <a href="#sheet">P4-A8 character sheet</a> · <a href="#inventory">P4-A9 inventory</a></p>'
    ]
    for scene in [*(s for s in STATES if s not in SHEETS), *(s for s in SIZES if not s.startswith("sheet-")), *SHEETS, *(s for s in SIZES if s.startswith("sheet-"))]:
        if scene==FIELD[0]:
            html.append('<h2 id="field">World interactions and itemization</h2><p>Witness testimony, danger, a rescue, recovered equipment and Force confirmations. Both clients use the same realm projections.</p>')
        if scene=="company-01":
            html.append('<h2 id="company">Company · 40 reference pairs and six additional scenes</h2><p>Production realm projections with arranged combat, equipment and advancement states. G opens the Company tab for formation and existing members. H opens Recruitment. Type lead for scout selection. The full class menus, tabbed sheets and ten equipment slots remain available. Scene 35 reviews combat escape. Each reference is independent of the live values and rolls.</p>')
        if scene=="inventory-01":
            html.append('<h2 id="inventory">P4-A9 · Inventory and loot</h2><p>Production inventory projections with arranged loot, injury, combat and settlement states. The existing six-tab sheet and class meters remain visible where applicable.</p>')
        if scene=="sheet-01":
            html.append('<h2 id="sheet">P4-A8 · Live character sheet</h2><p>Azra Oathscar · Warlock. Actual room, package, chosen training, pronouns and packed tonic replace sample details. Outside combat the sheet reports affordability. Native images reconstruct PTY cells. Inspect the additional Warrior, depleted Mage, compact and theme captures below.</p>')
        if scene == "fight-01":
            html.append('<h2 id="combat">Tactical combat</h2><p>The realm resolves each exchange. The clients present actions in order and retain the rolls in history. Outcome panels use the resolved battlefield. L opens the final history. Fixtures arrange injuries, intents, recent events and connection states for comparison. The last examples cover additional sizes and encounters.</p>')
        for platform in ["native", "ratzilla"]:
            file = OUT / f"{platform}-{scene}.png"
            if not file.exists():
                continue
            title = PACK_NAMES[PACKS.index(scene)] if scene in PACKS else scene.title()
            if scene in FIELD:
                title = ["Witness testimony", "Spore vent", "Blocked passage", "Generated equipment", "Compare the prize", "Field consequences", "Force danger", "Force the beam","Companion treatment","Trap save"][FIELD.index(scene)]
            if scene in ADVANCED:
                title = ["Level 20 attributes","Guardian capstone","Companion catch-up","Derrick Harness comparison","Mythic contract","Expedition abandonment"][ADVANCED.index(scene)]
            if scene in COMPANY:
                title = f"{COMPANY.index(scene)+1:02} · {COMPANY_LABELS[COMPANY.index(scene)]}"
            if scene in SHEETS:
                title=["Overview","Attributes","Skills","Abilities","Equipment","Traits","Inspect defense","Inspect Charisma","Inspect Investigation","Inspect Brand","Inspect Dirk","Inspect fire resistance","Depleted","Inspect Burn","All skills","Rested"][SHEETS.index(scene)]
            if scene in FIGHTS[:22]:
                title = ["Opening turn","Your turn","Spellbook","Choose target","Quick item","Tonic used","Inspect enemy","Enemy response","Zero mana","Defend","More","Flee","Boss encounter","Combat history","Realm chat","Victory","Death saves","Interrupted turn","Conditions","Escape successful","Defeat","Ward ready"][FIGHTS.index(scene)]
            html.append(f'<h2 id="{platform}-{scene}">{title} · {platform}</h2><section>')
            ref = reference(scene, platform)
            for label, path in [("Approved", ref), ("Rendered", file)]:
                if path:
                    if (scene in SHEETS or scene in COMPANY or scene in PACKS) and label == "Approved":
                        label = "Owner reference"
                    if scene not in SHEETS and scene not in PACKS and label == "Approved" and path.parent == OUT and not (REF.parent / "Termyra-Combat-Pack.zip").exists():
                        label = "Reference (previously extracted)"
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


BASE = "8a83388"


def baseline(path):
    return subprocess.check_output(["git","show",f"{BASE}:{path.as_posix()}"])


def baseline_images():
    files = subprocess.check_output(["git","ls-tree","-r","--name-only",BASE,"--",str(REF / "ref")],text=True)
    return [Path(path) for path in files.splitlines()]


def reference(scene, platform):
    if scene in SIZES or scene == "title":
        return None
    key={"combat":"fight-02","abilities":"fight-03","items":"fight-05","chat":"fight-15"}.get(scene,scene)
    if key in COMPANY or key in FIGHTS or key in SHEETS or key in PACKS:
        if not key[-2:].isdigit():
            return None
        dest = OUT / f"{platform}-approved-{key}.png"
        archive = REF.parent / ("Termyra-Company-Pack.zip" if key in COMPANY else "Termyra-Inventory-Pack.zip" if key in PACKS else "Termyra-Sheet-Pack.zip" if key in SHEETS else "Termyra-Combat-Pack.zip")
        if dest.is_symlink():
            raise ValueError(dest)
        if not archive.exists():
            # The owner may move the optional archive after initial extraction.
            return dest if dest.is_file() else None
        with zipfile.ZipFile(archive) as z:
            member, = [n for n in z.namelist() if n.startswith(f"ref/{platform}-{key[-2:]}-") or n==f"ref/{platform}-{key[-2:]}.png"]
            dest.write_bytes(z.read(member))
        return dest
    n = STATES.index(scene) + 1
    if n <= 16:
        pattern = f"{platform}-{n:02}-*.png"
        local = list((REF / "ref").glob(pattern))
        if local:
            (ref,) = local
            return ref
        # The owner can remove the unpacked reference tree. Keep the same
        # grid comparisons using the approved repository baseline.
        (source,) = [
            path for path in baseline_images() if path.match(pattern)]
        dest = OUT / source.name
        if dest.is_symlink():
            raise ValueError(dest)
        dest.write_bytes(baseline(source))
        return dest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["preview", "capture", "review"])
    parser.add_argument("scene", nargs="?", choices=STATES + ["foundation","inventory","equipment","compare","login-file", "login-consent"])
    parser.add_argument("options", nargs="?", default="")
    args = parser.parse_args()
    if (args.command == "review") != (args.scene is None):
        parser.error("Select one scene for preview or capture")
    args.scene = {"inventory":"inventory-02","equipment":"inventory-07","compare":"inventory-05"}.get(args.scene, args.scene)
    options = args.options.split()
    if args.scene == "foundation" and (args.command != "capture" or options):
        parser.error("Use capture foundation without a size")
    if args.command == "preview" and options == ["browser"]:
        if args.scene in ("login-file", "login-consent"):
            parser.error("Local credential previews are native only")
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
            "termyra-client",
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
        if args.scene == "foundation":
            capture(["tavern", "tavern-empty", "tavern-return", "company-02", "company-11", "company-13",
                     *(s for s in SIZES if s.startswith(("tavern-", "company-07-", "people-")))], size)
        else:
            capture([args.scene] if args.scene else STATES, size)


if __name__ == "__main__":
    main()
