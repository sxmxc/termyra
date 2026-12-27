"""Shared-account journeys on the live, independently admitted clients."""

from .browser import screen as visible, button, press
from functools import partial
from pathlib import Path
import json
import os
from support.gallery import screenshot
import re
import time
from playwright.sync_api import expect


def wait_for_canvas(page):
    # Poll from the harness. Page-side string compilation is blocked by the CSP.
    deadline = time.monotonic() + 10
    while not page.evaluate("document.querySelector('canvas').getBoundingClientRect().width<=innerWidth+1"):
        assert time.monotonic() < deadline, "Canvas did not fit after zoom"
        page.wait_for_timeout(50)


def exercise(page, term, capture, output, journey="all"):
    character = "Ar" + "".join(chr(97 + int(c, 16)) for c in os.urandom(5).hex())
    if journey == "gameplay":
        from .provisioning import quick, realm
        realm(page, "Ashenfall")
        quick(page, character)
        press(page, "Escape")
        visible(page, "Choose a realm")
        press(page, "r")
    else:
        browser_quick(page, character, output)
    if journey == "characters":
        os.write(term.master, b"r")
        term.expect(character, "1/5 active")
    else:
        expedition(page, term, character, capture, output)
    if journey == "gameplay":
        return
    time.sleep(1.05)
    native_management(term, character, capture)
    native_custom(term, character, capture)
    browser_custom(page, output)
    full_roster(page, term, capture, output)


def browser_custom(page, output):
    page.get_by_role("button", name="Ashenfall · Available").press("Enter")
    visible(page, "Characters   1/5 active")
    page.get_by_role("button", name="Custom create").click()
    visible(page, "Choose Race")
    button(page, "Goblin").click()
    visible(page, "> Goblin")
    expect(button(page, "Goblin")).to_be_focused()
    press(page, "Home")
    for title in ("Choose Race", "Choose Class"):
        visible(page, title)
        press(page, "Enter")
    visible(page, "Custom creation")
    screenshot(page, path=output / "custom.png")

    def choose(index):
        for _ in range(index):
            press(page, "ArrowDown")
        press(page, "Enter")

    choose(2)
    choose(0)
    visible(page, "Point cost")
    screenshot(page, path=output / "allocation.png")
    choose(0)
    choose(4)
    choose(0)
    time.sleep(1.05)
    choose(0)
    for _ in range(3):
        press(page, "ArrowDown")
    visible(page, "Incompatible with")
    screenshot(page, path=output / "traits.png")
    press(page, "Enter")
    visible(page, "Choose up to two compatible")
    press(page, "Escape")
    press(page, "ArrowUp")
    choose(0)
    choose(0)
    press(page, "ArrowDown")
    visible(page, "Acrobatics")
    screenshot(page, path=output / "skills.png")
    press(page, "Enter")
    choose(2)
    visible(page, "Package contents")
    screenshot(page, path=output / "equipment.png")
    choose(1)
    press(page, "Home")
    choose(1)
    visible(page, "Choose Background")
    choose(0)
    press(page, "Home")
    choose(0)
    page.get_by_label("Name", exact=True).fill("Draft")
    press(page, "Escape")
    choose(0)
    assert page.get_by_label("Name", exact=True).input_value() == "Draft"
    press(page, "Escape")
    visible(page, "Custom creation")
    press(page, "Escape")
    visible(page, "Characters   1/5 active")


def select(page, name):
    for _ in range(5):
        if page.evaluate("document.activeElement.ariaLabel") == name:
            return
        press(page, "ArrowDown")
    raise AssertionError("Missing character")


def full_roster(page, term, capture, output):
    for number in range(2, 6):
        time.sleep(1.05)
        press(page, "q")
        visible(page, "Choose Race")
        press(page, "Enter")
        button(page, "Mage").click()
        visible(page, "Choose Class")
        visible(page, "> Mage")
        button(page, "Select").click()
        visible(page, "Ash Staff")
        assert "Ash Staff" in page.locator("pre").text_content()
        candidate = "El" + "".join(chr(97 + int(c, 16)) for c in os.urandom(6).hex())
        page.get_by_label("Name", exact=True).fill(candidate)
        button(page, "Review").click()
        visible(page, "Create " + candidate + "?")
        press(page, "y")
        visible(page, f"Characters   {number}/5 active")
        expect(page.get_by_role("button", name=candidate, exact=True)).to_be_focused()
    expect(page.get_by_role("button", name="Quick create")).to_have_count(0)
    screenshot(page, path=output / "full.png")
    os.write(term.master, b"r")
    capture(term, "full", "5/5 active", candidate)
    os.write(term.master, b"i")
    term.expect("Inspection", "[Overview]", "Armor class")
    os.write(term.master,b"\x1b[C\x1b[C")
    term.expect("[Skills]", "trained", "SOURCE")
    os.write(term.master, b"\x1b")
    term.expect("5/5 active", "[M] Manage")
    operations = [
        ("m", "Manage " + candidate),
        ("d", "Delete " + candidate),
        ("y", "Characters   4/5 active"),
        ("a", "Archives"),
        ("m", "Manage " + candidate),
        ("u", "Restore " + candidate),
        ("y", "Characters   5/5 active"),
        ("m", "Manage " + candidate),
        ("t", "Retire " + candidate),
        ("y", "Characters   4/5 active"),
    ]
    for key, title in operations:
        if key == "m":
            select(page, candidate)
        press(page, key)
        visible(page, title)
    press(page, "Escape")
    visible(page, "Choose a realm")


def browser_quick(page, character, output):
    page.get_by_role("button", name="Ashenfall · Available").press("Enter")
    page.get_by_role("button", name="Quick create").click()
    visible(page, "Choose Race")
    screenshot(page, path=output / "race.png")
    for kind, n in [("Race", 8), ("Class", 9)]:
        visible(page, "Choose " + kind)
        seen = set()
        for _ in range(8):
            name = page.evaluate("document.activeElement.ariaLabel")
            assert name
            visible(page, "> " + name)
            seen.add(name)
            press(page, "ArrowDown")
        if kind == "Class":
            visible(page, "> Warrior")
            press(page, "ArrowRight")
            visible(page, "Training options")
            press(page, "ArrowLeft")
            seen.add("Warrior")
            screenshot(page, path=output / "warrior.png")
            press(page, "f")
        assert len(seen) == n, seen
        press(page, "Enter")
    visible(page, "Character identity")
    page.get_by_label("Name", exact=True).fill("12")
    button(page, "Review").click()
    visible(page, "Use 3-24")
    page.get_by_role("button", name="Suggest name").click()
    expect(page.get_by_label("Name", exact=True)).to_have_value(re.compile(".{3,24}"))
    page.get_by_label("Name", exact=True).fill(character)
    page.get_by_label("Pronouns").fill("they/them")
    screenshot(page, path=output / "identity.png")
    page.locator("html").evaluate("el=>el.style.zoom='150%'")
    wait_for_canvas(page)
    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
    screenshot(page, path=output / "zoom.png")
    page.locator("html").evaluate("el=>el.style.zoom=''")
    page.set_viewport_size({"width": 320, "height": 640})
    wait_for_canvas(page)
    assert page.get_by_label("Name", exact=True).input_value() == character
    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
    screenshot(page, path=output / "draft.png")
    page.set_viewport_size({"width": 1200, "height": 760})
    page.get_by_role("button", name="Review", exact=True).click()
    visible(page, "Create " + character + "?")
    screenshot(page, path=output / "review.png")
    press(page, "y")
    button(page, character).wait_for()
    expect(page.get_by_role("status")).to_have_text("Character saved.")
    visible(page, "Character saved.")
    screenshot(page, path=output / "roster.png")
    time.sleep(1.05)
    press(page, "i")
    visible(page, "Inspection")
    press(page, "Escape")
    button(page, character).wait_for()
    press(page, "Enter")
    visible(page,"DUNGEON MASTER")
    press(page,"x")
    visible(page, "The Tin Bell")
    visible(page, character)
    screenshot(page, path=output / "tavern.png")
    press(page, "c")
    visible(page, "Character sheet")
    screenshot(page, path=output / "selected.png")
    press(page, "Escape")
    visible(page, "The Tin Bell")
    visible(page, character)
    press(page, "Escape")
    press(page, "l")
    button(page, character).wait_for()
    press(page, "m")
    visible(page, "Manage " + character)
    press(page, "d")
    visible(page, "Delete " + character + "?")
    screenshot(page, path=output / "delete.png")
    press(page, "Escape")
    button(page, character).wait_for()
    press(page, "Escape")
    visible(page, "Choose a realm")


def native_management(term, character, capture):
    capture(term, "roster", character, "1/5 active")
    os.write(term.master, b"\r")
    capture(term, "tavern", character, "The Tin Bell", "Adventure board")
    capture(term, "settled", "The Tin Bell")
    os.write(term.master, b"r")
    capture(term, "rest", "Restore full HP")
    os.write(term.master, b"\x1b")
    term.expect("The Tin Bell", "Safe location", absent=("REST UPSTAIRS",))
    os.write(term.master, b"b")
    capture(term, "board", "ADVENTURE BOARD")
    os.write(term.master, b"\r")
    capture(term, "departure", "Depart")
    os.write(term.master, b"\x1b")
    term.expect("ADVENTURE BOARD", absent=("PREPARE EXPEDITION",))
    os.write(term.master, b"\x1b")
    term.expect("Safe location")
    os.write(term.master, b"c")
    capture(term, "selected", "Character sheet", character, "they/them")
    os.write(term.master, b"\x1b")
    term.expect("The Tin Bell", absent=("they/them",))
    os.write(term.master, b"\x1b")
    term.expect("Game menu")
    os.write(term.master, b"l")
    term.expect("1/5 active", "[M] Manage")
    os.write(term.master, b"m")
    term.expect("Manage " + character)
    os.write(term.master, b"d")
    capture(term, "delete", "Delete " + character + "?", "7 days")
    os.write(term.master, b"y")
    term.expect("No active characters.")
    os.write(term.master, b"a")
    capture(term, "archive", "Recoverable", character)
    os.write(term.master, b"m")
    term.expect("Manage " + character)
    os.write(term.master, b"u")
    term.expect("Restore " + character + "?")
    os.write(term.master, b"y")
    term.expect("1/5 active", "[M] Manage")
    os.write(term.master, b"m")
    term.expect("Manage " + character)
    os.write(term.master, b"t")
    term.expect("Retire " + character + "?", "Permanent")
    os.write(term.master, b"y")
    term.expect("No active characters.")


def native_custom(term, character, capture):
    # Reauthorize on a fresh socket between the lifecycle and creation bursts.
    os.write(term.master, b"\x1b")
    term.expect("Choose a realm", "Available")
    os.write(term.master, b"1")
    term.expect("No active characters.")
    os.write(term.master, b"a")
    term.expect("Retired", character)
    os.write(term.master, b"a")
    term.expect("No active characters.")
    os.write(term.master, b"c")
    capture(term, "race", "Choose Race")
    down = b"\x1b[B"
    for race in (
        "Dwarf",
        "Elf",
        "Gnome",
        "Goblin",
        "Halfling",
        "Human",
        "Orc",
        "Tiefling",
    ):
        term.expect("> " + race)
        os.write(term.master, down)
    term.expect("> Dwarf")
    os.write(term.master, b"\r")
    term.expect("Choose Class", "[N] More classes")
    for role in (
        "Bard",
        "Cleric",
        "Druid",
        "Mage",
        "Paladin",
        "Ranger",
        "Rogue",
        "Warlock",
    ):
        term.expect("> " + role)
        os.write(term.master, down)
    term.expect("> Warrior")
    os.write(term.master, b"f")
    term.expect("> Bard")
    os.write(term.master, b"n")
    capture(term, "warrior", "Warrior", "[F] First", "[Left/Right] Tabs")
    os.write(term.master, b"f")
    term.expect("Choose Class", "> Bard")
    os.write(term.master, b"\r")
    capture(term, "custom", "Custom creation", "Identity and review")
    os.write(term.master, b"\x1b[B\r")
    term.expect("Choose Background")
    os.write(term.master, b"\r")
    term.expect("Custom creation", "Identity and review")
    time.sleep(1.05)
    os.write(term.master, down + b"\r\r")
    capture(term, "allocation", "Choose Attributes", "Point cost", "over budget")
    os.write(term.master, b"\r")
    term.expect("Customize build")
    os.write(term.master, down * 3 + b"\r\r")
    term.expect("Choose Training")
    os.write(term.master, down)
    capture(term, "skills", "> Acrobatics", "Available for this slot")
    os.write(term.master, b"\r")
    term.expect("Customize build")
    os.write(term.master, down + b"\r")
    term.expect("Choose Traits", "> Deep Sleeper")
    os.write(term.master, b"\r")
    term.expect("Customize build")
    os.write(term.master, b"\r")
    term.expect("Choose Traits")
    os.write(term.master, down * 3)
    capture(term, "traits", "> Restless", "Incompatible with", "Deep Sleeper")
    os.write(term.master, b"\r")
    term.expect("Choose up to two compatible traits.")
    os.write(term.master, b"\x1b")
    term.expect("Customize build")
    os.write(term.master, down + b"\r")
    capture(term, "equipment", "Choose Equipment", "Package contents")
    os.write(term.master, down + b"\r")
    term.expect("Customize build")
    time.sleep(1.05)
    os.write(term.master, b"\x1b[H\r")
    capture(term, "identity", "Character identity", "Suggest name")
    os.write(term.master, character.encode() + b"\rthey/them")
    term.expect("> Pronouns", "they/them")
    for height, width in [(24, 80), (30, 100), (40, 120), (50, 160)]:
        term.resize(height, width)
        term.expect("─" * (width - 4), character, "they/them")
    term.resize(12, 28)
    term.expect("Resize")
    term.resize(18, 38)
    capture(term, "draft", character, "they/them", "─" * 38)
    term.resize(24, 100)
    term.expect("─" * 96, character, "they/them")
    os.write(term.master, b"\r\r")
    capture(term, "review", "Create " + character + "?", "[Y] Create")
    os.write(term.master, b"\r\x1b[C")
    term.expect("Create " + character + "?", "Base Add Total Mod Cost")
    os.write(term.master,b"\x1b[C")
    term.expect("trained skills")
    os.write(term.master, b"y")
    term.expect("Name taken")
    os.write(term.master, b"\t\t\t")
    term.expect("> Suggest name")
    os.write(term.master, b"\r")
    term.expect("Character identity", "> Name", "[Tab] Next")
    os.write(term.master, b"\r\r\r")
    term.expect("[Y] Create")
    os.write(term.master, b"y")
    capture(term, "saved", "1/5 active", "Character saved.")


def generated_spec(request, *, sites, inhabitants=(), followup=False, bounty=10, **changes):
    # Pin the reward from production content. Draw placements, checks, equipment
    # and occupants through the realm's ordinary generation and simulation.
    row, = (r for p in Path("content/play/requests").glob("*.json")
            for r in json.loads(p.read_text()) if r["id"] == request)
    quest = {k: row[k] for k in ("id", "request", "task", "ending", "skill")}
    quest.update(all=row.get("all", []), any=row.get("any", []), followup=followup, bounty=bounty)
    spec = dict(level=1, family="mine", name="Cinderdeep", sites=sites, quest=quest,
                size=12, threat=0, inhabitants=inhabitants)
    spec.update(changes)
    return json.dumps(spec).replace("'", "''")


def mine_offer(character, slot):
    # A reproducible quest on the disposable realm. Its rooms, inhabitants,
    # loot and checks use the production generator.
    from .private import sql
    assert re.fullmatch("[A-Za-z]+", character) and slot in (0, 1)
    spec = generated_spec("mine_approach", sites=["signal"],
                          inhabitants=["borer", "clicker"], seed=177348, size=13)
    assert sql(f"""UPDATE play_states s SET state=jsonb_set(state,'{{board,entries,{slot},spec}}','{spec}'::jsonb)
      FROM characters c WHERE s.character_id=c.id AND s.realm=c.realm AND s.owner=c.owner
      AND c.creation->'draft'->>'name'='{character}' AND s.revision=1 RETURNING 1""", normal=True) == "1"


def dungeon_message(screen):
    # Map and party panels share the same rows as the wrapped DM text.
    rows = screen.partition("DUNGEON MASTER")[2].splitlines()
    return " ".join(row.split("│")[1].strip() for row in rows if "│" in row).strip()


def expedition(page, term, character, capture, output):
    """Hand an unfinished encounter to the other client and explore by visible exits."""
    # Pace the whole expedition, including departure and inventory. A key can
    # trigger multiple requests, and capture-free runs have no screenshot delays.
    from . import browser
    press = partial(browser.press, delay_ms=100)

    page.get_by_role("button", name="Ashenfall · Available").press("Enter")
    page.get_by_role("button", name=character, exact=True).press("Enter")
    if not page.locator("pre").filter(has_text="The Tin Bell").count():
        expect(page.locator("pre")).to_contain_text(re.compile("DUNGEON MASTER|Safe location"))
    if "DUNGEON MASTER" in page.locator("pre").text_content():
        press(page,"x")
    visible(page, "The Tin Bell")
    mine_offer(character, 0)
    press(page, "Escape")
    press(page, "l")
    button(page, character).press("Enter")
    visible(page, "The Tin Bell")
    visible(page, character)
    press(page, "r")
    visible(page, "Restore full HP")
    screenshot(page, path=output / "rest.png")
    press(page, "Escape")
    press(page, "i")
    visible(page, "BACKPACK")
    press(page,"k")
    visible(page,"Main hand")
    visible(page,"Off hand")
    press(page, "Escape")
    button(page, "Adventure board").click()
    visible(page, "ADVENTURE BOARD")
    visible(page,"Explore ·")
    screenshot(page, path=output / "board.png")
    press(page, "q")
    press(page, "Enter")
    visible(page, "Depart")
    screenshot(page, path=output / "departure.png")
    press(page, "c")
    visible(page, "Character sheet")
    button(page, "Skills").click()
    visible(page, "[Skills]")
    button(page, "All").click()
    visible(page, "[F] Trained")
    press(page, "Enter")
    visible(page, "INSPECT /")
    expect(button(page,"Abilities")).to_have_count(0)
    press(page,"Escape")
    press(page,"Escape")
    visible(page, "PREPARE EXPEDITION")
    press(page, "d")
    visible(page, "Exits ")
    screenshot(page, path=output / "mine.png")
    def command(text):
        field = page.get_by_label("Command", exact=True)
        expect(field).to_be_focused()
        field.fill(text)
        press(page, "Enter")

    def frame():
        return page.locator("pre").text_content()

    field = page.get_by_label("Command", exact=True)
    for key in ("~", "Shift+Backquote"):
        expect(field).to_be_focused()
        press(page, key)
        visible(page, "DUNGEON MAP")
        press(page, "Escape")
        expect(field).to_have_value("")
    field.fill("/realm draft")
    press(page, "~")
    expect(field).to_have_value("/realm draft~")
    command("score")
    visible(page, "Saved gold")
    press(page, "Escape")
    expect(page.get_by_label("Command", exact=True)).to_be_focused()
    command("examine nonexistent statue")
    visible(page,"No matching item here.")
    expect(page.get_by_label("Command", exact=True)).to_be_focused()
    # Equipment now comes from caches and victories. Walking into a room
    # gives no free equipment. This seed has a trapped pay chest by the entry.
    first = "West"
    visible(page, first + "?")
    command("go " + first)
    visible(page, "Pay chest")
    command("examine pay chest")
    visible(page, "strip of lead")
    command("actions trigger")
    visible(page, "Failure can spring the trap")
    command("open pay chest")
    visible(page, "Trap sprung")
    command("search belongings")
    visible(page, "Pit Helmet")
    button(page,"Command").first.click()
    command("take pit helmet")
    visible(page,"TAKE ITEMS?")
    press(page,"Enter")
    visible(page,"Took Steel Pit Helmet")
    press(page,"Escape")
    command("drop pit helmet")
    visible(page,"DROP ITEMS?")
    press(page,"Enter")
    visible(page,"Dropped Steel Pit Helmet")
    press(page,"Escape")
    command("get helmet")
    visible(page,"TAKE ITEMS?")
    press(page,"Enter")
    visible(page,"Took Steel Pit Helmet")
    press(page,"Escape")
    command("equip helmet")
    visible(page,"COMPARE / HEAD")
    armor = next(line for line in frame().splitlines() if "Armor class" in line and "+1" in line)
    proposed = re.findall(r"\d+",armor)[-2]
    press(page,"Enter")
    visible(page,"Equipped Steel Pit Helmet")
    press(page,"s")
    visible(page,"Character sheet")
    assert re.search(r"Armor class\s+"+proposed+r"\b",frame())
    print("Loot retrieved and equipped, sheet armor matches comparison", flush=True)
    press(page,"Escape")
    press(page,"Escape")
    # Opening the trapped cache can attract a patrol. It reaches us as
    # we enter the altar room. Inspecting actions costs no simulation turn.
    second = "North"
    visible(page, second + "?")
    command(second)
    visible(page, "Salt altar")
    visible(page, "about to attack")
    field = page.get_by_label("Command", exact=True)
    field.fill("help search")
    page.locator("html").evaluate("el=>el.style.zoom='150%'")
    wait_for_canvas(page)
    expect(field).to_have_value("help search")
    page.locator("html").evaluate("el=>el.style.zoom=''")
    command("map")
    visible(page, "DUNGEON MAP")
    press(page, "ArrowRight")
    press(page, "Escape")
    expect(field).to_be_focused()
    press(page, "Escape")
    press(page, "l")
    os.write(term.master, b"r")
    term.expect(character, "1/5 active", "On expedition", "Armor class")
    os.write(term.master, b"\r")
    capture(term, "mine", "Salt altar", "about to attack")
    assert " ".join(term.screen.display).count("Inventory updated.") <= 1
    print("Native DM", dungeon_message("\n".join(term.screen.display)), flush=True)
    # Wait for the input to appear before submitting it after a resize.
    def resized_command(rows, cols, text):
        term.resize_and_wait(rows, cols)
        os.write(term.master, text.encode())
        term.expect("> " + text)
        os.write(term.master, b"\r")

    for rows, cols in [(24,80),(32,120)]:
        resized_command(rows, cols, "actions salt altar")
        term.expect("pray", absent=("> actions salt altar",))
        capture(term,f"approaches-{cols}", "Salt altar", "DUNGEON MASTER", "pray")
    resized_command(24, 100, "eq")
    term.expect("Pit Helmet","EQUIPPED")
    print("Equipment persisted through terminal handoff", flush=True)
    os.write(term.master,b"\x1b")
    term.expect("Exits ")
    os.write(term.master, b"\x1b")
    term.expect("Game menu")
    os.write(term.master, b"l")
    term.expect("1/5 active")
    button(page,character).press("Enter")
    visible(page, "about to attack")
    # Add a carried stack with a fresh key at the start of the item menu.
    from .private import sql
    assert re.fullmatch("[A-Za-z]+",character)
    assert sql(f"""UPDATE play_states s SET state=jsonb_set(jsonb_set(jsonb_set(
      s.state, '{{inventory,stacks}}', jsonb_build_array(jsonb_build_object(
          'key',(s.state#>>'{{inventory,next}}')::int+1,'item','rowan','count',1,
          'found',false,'worn',null,'room',null)) || (s.state#>'{{inventory,stacks}}')),
      '{{inventory,next}}',to_jsonb((s.state#>>'{{inventory,next}}')::int+1)),
      '{{hero,hp}}',to_jsonb((s.state->'hero'->>'max_hp')::int-1))
      FROM characters c WHERE s.character_id=c.id AND s.realm=c.realm AND s.owner=c.owner
      AND c.creation->'draft'->>'name'='{character}' RETURNING 1""",normal=True)=="1"
    command("wait")
    visible(page, "YOUR TURN")
    visible(page,"ROUND 01")
    press(page,"i")
    visible(page,"INSPECT /")
    visible(page,"Lv 1")
    press(page,"Escape")
    press(page,"2")
    visible(page,"COST")
    press(page,"ArrowDown")
    press(page,"Enter")
    visible(page,"CHOOSE TARGET")
    press(page,"Escape")
    press(page,"Escape")
    press(page,"3")
    visible(page,"Rowan cordial")
    press(page,"Enter")
    visible(page,"ROWAN CORDIAL")
    press(page,"Enter")
    visible(page,"Quick spent")
    screenshot(page, path=output / "battle.png")
    page.set_viewport_size({"width": 360, "height": 640})
    wait_for_canvas(page)
    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
    screenshot(page, path=output / "battle-narrow.png")
    page.set_viewport_size({"width": 1200, "height": 760})
    press(page, "Escape")
    press(page, "l")
    button(page, character).wait_for()
    press(page, "Escape")
    visible(page, "Choose a realm")

    if not any(character in line for line in term.screen.display):
        os.write(term.master, b"r")
    term.expect(character, "1/5 active", "[M] Manage")
    os.write(term.master, b"\r")
    capture(term, "battle", "ROUND 01", "Attack", "Defend","Quick spent")
    os.write(term.master,b"5\x1b[A\r")
    term.expect("Character sheet", "Armor class", "Supplies")
    os.write(term.master,b"\x1b")
    term.expect("MORE","Character Sheet","Quick spent")
    os.write(term.master, b"1")
    term.expect("CHOOSE TARGET", "Quick spent")
    os.write(term.master,b"\r")
    term.expect("ORDER", absent=("Waiting for realm","CHOOSE TARGET","PLAYBACK"))
    if "VICTORY" not in " ".join(term.screen.display):
        os.write(term.master,b"l")
        term.expect("HISTORY", " vs AC ")
        os.write(term.master,b"\x1b")
        term.expect("COMBAT LOG", absent=("HISTORY",))
    if any("VICTORY" in line for line in term.screen.display):
        os.write(term.master,b"\r")
        capture(term, "mine-victory", "Exits ", "DUNGEON MASTER", "lies defeated")
        print("Native DM", dungeon_message("\n".join(term.screen.display)), flush=True)
    os.write(term.master, b"\x1b")
    term.expect("Game menu")
    os.write(term.master, b"l")
    term.expect("1/5 active", "[M] Manage")

    page.get_by_role("button", name="Ashenfall · Available").press("Enter")
    page.get_by_role("button", name=character, exact=True).press("Enter")
    expect(page.locator("pre")).to_contain_text(re.compile(r"ROUND 02|Exits |DOWNED"))
    opposite = {"North": "South", "East": "West", "South": "North", "West": "East"}
    route = [opposite[first], opposite[second]]
    for _ in range(100):
        if "LEVEL UP · EARNED" in frame():
            press(page,"Escape")
        if "The Tin Bell" in page.locator("pre").text_content():
            assert any(
                word in page.locator("pre").text_content()
                for word in ("Complete", "Rescued", "Revived")
            )
            completed = "Complete" in frame()
            screenshot(page, path=output / "settled.png")
            break
        view = frame()
        if any(label in view for label in ("Roll death save","VICTORY","RECOVERY")):
            press(page, "Enter")
        elif "YOUR TURN" in view:
            if any(("Surface" in line or "Crush" in line) for line in view.split("ORDER")[0].splitlines()):
                press(page,"4")
            else:
                press(page,"2")
                visible(page,"COST")
                # The selected ability persists between rounds. A depleted
                # ability elsewhere in the list does not describe this row.
                for _ in range(4):
                    if "> Cutting Note" in frame():
                        break
                    press(page,"ArrowDown")
                visible(page,"> Cutting Note")
                press(page,"Enter")
                visible(page,"CHOOSE TARGET")
            press(page,"Enter")
        elif "10 gold due" in view and not re.search(r"Take \d+ gold", view):
            command("return")
            visible(page, "Return for 10 gold?")
            press(page, "y")
        elif re.search(r"Take \d+ gold", view):
            command("take all")
        else:
            exits = next(line for line in view.splitlines() if "Exits " in line)
            new = re.search(r"(North|South|East|West)\?", exits)
            if new:
                route.append(opposite[new[1]])
                command(new[1])
            else:
                command(route.pop())
        expect(page.locator("pre")).not_to_have_text(view)
    else:
        raise AssertionError("expedition did not settle")
    press(page, "Escape")
    page.get_by_role("button", name="Return to roster", exact=True).wait_for()
    press(page, "l")
    button(page, character).press("Enter")
    visible(page, "The Tin Bell")
    press(page,"i")
    visible(page, "BACKPACK")
    press(page,"k")
    visible(page, "EQUIPPED")
    assert ("Pit Helmet" in frame()) == completed
    print("Reopened equipment after", "completion" if completed else "rescue", flush=True)
    press(page, "Escape")
    press(page, "Escape")
    press(page,"l")
    button(page, character).wait_for()
    press(page, "Escape")
    visible(page, "Choose a realm")


def focused(stack, journey, restart):
    """Enter the shared character journey directly on a disposable realm."""
    import tempfile
    from . import secure, social
    name,password=social.register()
    home=stack.enter_context(tempfile.TemporaryDirectory())
    secure.trust_local_ca(home)
    pw=stack.enter_context(secure.sync_playwright())
    env={k:v for k,v in os.environ.items() if not k.endswith(("_TEST_URL","_SERVICE_KEY","_DB_PASSWORD"))}
    browser=pw.chromium.launch(env=dict(env,HOME=home,XDG_CONFIG_HOME=home))
    stack.callback(browser.close)
    page=browser.new_page()
    page.goto(secure.ORIGIN)
    visible(page,"Account online")
    press(page,"l")
    page.get_by_label("Username or email").fill(name)
    page.get_by_label("Password",exact=True).fill(password)
    press(page,"Enter")
    visible(page,"Available")
    term=secure.Terminal(stack,"127.0.0.1:8080", **({"NO_COLOR":"1"} if journey=="story" else {}))
    term.expect("Account online")
    os.write(term.master,f"l{name}\r{password}\r".encode())
    term.expect("Ashenfall","Available")
    os.write(term.master,b"1")
    term.expect("No active characters.")
    if journey == "people":
        from .people import exercise_people
        from .provisioning import native
        return exercise_people(page, term, restart, lambda: native(stack, home, name, password))
    if journey == "story":
        from .story import exercise_story
        return exercise_story(page, term, restart)
    exercise(page,term,secure.capture,secure.OUT,journey)
    if journey=="gameplay":
        from .private import sql
        # Subsequent visits draw geography separately from the posting.
        # Pair each fixture with the stream state that draws its tested map.
        def issue(offer, opportunities, slot=0):
            assert sql(f"""UPDATE play_states SET state=jsonb_set(jsonb_set(state,
              '{{board,entries,{slot},spec}}','{offer}'::jsonb),'{{opportunities}}','{opportunities}')
              WHERE state->>'context'='Home' RETURNING 1""",normal=True)=="1"
        # A generated Dire rescue with independent side approaches on either
        # side of the entrance. The rolls and consequences are real.
        issue(generated_spec("ransom", seed=2733, sites=["escort", "goods", "signal"],
                             family="crypt",
                             name="Blackstone Ossuary", level=20, threat=4, size=12,
                             bounty=56), 13064056694810540113)
        def state():
            return json.loads(sql("SELECT state::text FROM play_states",normal=True))
        def command(line):
            page.get_by_label("Command",exact=True).fill(line)
            press(page,"Enter")
        def dm(text):
            for _ in range(100):
                message = dungeon_message(page.locator("pre").text_content())
                if text in message:
                    print("Browser DM", message.split("> ")[-1].strip(), flush=True)
                    return
                page.wait_for_timeout(50)
            raise AssertionError((text, message))
        def trade(line):
            time.sleep(1.05)
            button(page,"Command").first.click()
            command(line)
            visible(page,line.split()[0].upper()+"?")
            press(page,"Enter")
            expect(page.locator("pre")).not_to_contain_text(line.split()[0].upper()+"?")
            visible(page,{
                "sell helmet": "Sold Steel Pit Helmet.",
                "buyback helmet": "COMPARE / HEAD",
                "deposit helmet": "Stored Steel Pit Helmet.",
                "withdraw helmet": "Withdrew Steel Pit Helmet.",
                "buy pearl brine": "Bought Pearl brine.",
                "sell pearl brine": "Sold Pearl brine.",
            }[line])
        button(page,"Ashenfall · Available").press("Enter")
        visible(page,"1/5 active")
        press(page,"Enter")
        visible(page,"The Tin Bell")
        # The previous expedition can leave the founder on a single hit
        # point. Rest before testing a deliberately damaging alternative.
        press(page,"r")
        visible(page,"Restore full HP")
        press(page,"r")
        visible(page,"Rest complete")
        press(page,"b")
        visible(page,"ADVENTURE BOARD")
        press(page,"q")
        press(page,"Enter")
        visible(page,"PREPARE EXPEDITION")
        press(page,"d")
        visible(page,"Exits ")
        command("south")
        command("east")
        command("south")
        dm("porter")
        command("talk porter")
        dm("Who sent you?")
        command("persuade porter")
        dm("countersign")
        command("actions porter")
        dm("threaten")
        time.sleep(1.05)
        command("intimidate porter")
        dm("alerts nearby foes")
        command("north")
        command("west")
        command("north")
        dm("Back at")
        time.sleep(1.05)
        command("north")
        dm("A taut wire runs to a row of bells")
        command("seal alarm wire")
        dm("pulls taut")
        before=state()
        command("actions wire")
        dm("Force leaves")
        command("force wire")
        visible(page,"USE FORCE")
        page.set_viewport_size({"width":420,"height":700})
        wait_for_canvas(page)
        visible(page,"Cancel")
        screenshot(page,path=secure.OUT/"force-narrow.png")
        press(page,"Escape")
        assert state()==before
        page.set_viewport_size({"width":1200,"height":760})
        command("force wire")
        visible(page,"USE FORCE")
        press(page,"y")
        dm("loose end")
        command("south")
        dm("Back at")
        time.sleep(1.05)
        command("withdraw")
        visible(page,"forfeit 56 gold bounty")
        visible(page,"Field")
        for part in ["Completion", "Bonus"]:
            expect(page.locator("pre")).not_to_contain_text(part)
        screenshot(page,path=secure.OUT/"withdraw.png")
        press(page,"y")
        if "LEVEL UP · EARNED" in page.locator("pre").text_content():
            press(page,"Escape")
        visible(page,"Withdrew · no bounty")
        print("Dire rescue, failed persuasion and environmental check, alternatives, Force cancel and withdrawal passed",flush=True)
        press(page,"Escape")
        visible(page,"Game menu")
        press(page,"l")
        visible(page,"1/5 active")
        issue(generated_spec("scales", seed=498, size=9,
                             sites=["filings", "audit", "filings_account", "signal"]),
              18306461156973728867)
        press(page,"Enter")
        visible(page,"The Tin Bell")
        press(page,"r")
        visible(page,"Restore full HP")
        press(page,"r")
        visible(page,"Rest complete")
        assert state()["xp"]>=60 and state()["gold"]>=12
        press(page,"i")
        visible(page,"BACKPACK")
        for key in ("k","ArrowDown","ArrowDown","c"):
            press(page,key)
        visible(page,"COMPARE / HEAD")
        press(page,"Enter")
        visible(page,"Unequipped Steel Pit Helmet")
        press(page,"Escape")
        time.sleep(1.05)
        press(page,"m")
        visible(page,"Orla Reed")
        helmet=next(s for s in state()["inventory"]["stacks"] if s["item"]=="helm")
        assert helmet["roll"]["name"]=="Steel Pit Helmet"
        press(page, "ArrowRight")
        for _ in range(len(state()["inventory"]["stacks"])):
            if re.search(r"> [^\n]*Pit Helmet", page.locator("pre").text_content()):
                break
            press(page, "ArrowDown")
        press(page, "s")
        visible(page, "SELL?")
        visible(page, "Steel Pit Helmet")
        press(page, "Escape")
        assert helmet in state()["inventory"]["stacks"]
        trade("sell helmet")
        assert state()["inventory"]["account"]["sales"][0][0]==helmet
        trade("buyback helmet")
        press(page,"Escape")
        press(page,"Escape")
        press(page,"m")
        visible(page,"Orla Reed")
        assert helmet in state()["inventory"]["stacks"]
        trade("deposit helmet")
        trade("withdraw helmet")
        assert helmet in state()["inventory"]["stacks"]
        def brine(snapshot):
            return sum(s["count"] for s in snapshot["inventory"]["stacks"]
                       if s["item"]=="brine" and s["room"] is None)
        initial=brine(state())
        trade("buy pearl brine")
        assert brine(state())==initial+1
        press(page,"Escape")
        time.sleep(1.05)
        press(page,"b")
        visible(page,"ADVENTURE BOARD")
        press(page,"q")
        visible(page,"weighmaster or mint assayer")
        press(page,"Enter")
        visible(page,"PREPARE EXPEDITION")
        press(page,"d")
        visible(page,"Exits ")
        command("east")
        visible(page,"clerk")
        command("east")
        dm("Fine brass filings")
        command("investigate filings")
        dm("source of the metal")
        command("west")
        visible(page,"clerk")
        time.sleep(1.05)
        command("talk to clerk")
        dm("The pans balance empty")
        command("east")
        dm("Fine brass filings")
        command("actions filings")
        dm("brass filings · investigate")
        command("investigate filings")
        dm("fresh cuts on the standard weights")
        time.sleep(1.05)
        command("west")
        command("south")
        command("east")
        dm("a pair of tongs")
        command("talk assayer")
        dm("I know every scratch")
        dm("Bounty due on return")
        assert any(s.get("roll") and " bounty " in s["roll"]["origin"] for s in state()["inventory"]["stacks"])
        command("return")
        visible(page,"Return for 10 gold?")
        press(page,"y")
        if "LEVEL UP · EARNED" in page.locator("pre").text_content():
            press(page,"Escape")
        visible(page,"The Tin Bell")
        visible(page,"Complete")
        assert state()["record"]["receipt"]["bounty"]==10,state()["record"]["receipt"]
        consignment=state()["inventory"]["account"]["consignments"]
        lead_offer=next(e["spec"] for e in state()["board"]["entries"] if e["spec"].get("quest", {}).get("followup"))
        assert lead_offer["family"]=="mine" and lead_offer["quest"]["id"]!="scales"
        print("Witness corroboration, failed investigation, changed approach, gear prize, referral and exact buyback passed",flush=True)
        press(page,"Escape")
        visible(page,"Game menu")
        press(page,"l")
        visible(page,"1/5 active")
        # Keep the earned referral and arrange a repeatable collapse layout
        # at low threat for the three-actor contact and rescue below.
        issue(generated_spec("missing_shift", seed=187, sites=["survey", "signal"],
                             inhabitants=["rat"], followup=True),
              11710107759277408275)
        press(page,"Enter")
        visible(page,"The Tin Bell")
        press(page,"i")
        visible(page,"BACKPACK")
        press(page,"Escape")
        time.sleep(1.05)
        press(page,"l")
        visible(page,"ADVANCEMENT")
        visible(page,"[Enter] Apply")
        press(page,"x")
        founder=sql("SELECT creation->'draft'->>'name' FROM characters",normal=True)
        visible(page,founder)
        press(page,"Enter")
        visible(page,"TRAINING COMPLETE")
        press(page,"x")
        visible(page,f"{founder} Lv 2")
        press(page,"Escape")
        press(page,"h")
        visible(page,"RECRUITMENT")
        candidates=state()["company"]
        press(page,"Escape")
        press(page,"h")
        visible(page,"RECRUITMENT")
        assert state()["company"]==candidates
        assert state()["hero"]["level"]==2
        for fee,size in [(0,2),(8,3)]:
            press(page,"Enter")
            visible(page,f"Fee {fee} g")
            press(page,"Enter")
            visible(page,f"{size}/4 active")
            joined = state()["company"]["members"][-1]["name"]
            visible(page, f"Hired {joined} · Deployed")
        print("Stored and withdrew helmet, bought supply, advanced founder and hired two",flush=True)
        press(page,"Escape")
        press(page,"g")
        visible(page,"[G] Gear")
        press(page,"s")
        visible(page,"Character sheet")
        press(page,"l")
        visible(page,"ADVANCEMENT")
        for key, role in [("q","1/3 Player"),("e","2/3 Deployed"),("e","3/3 Deployed")]:
            time.sleep(1.05)
            press(page,key)
            visible(page,role)
            visible(page,"ADVANCEMENT")
        press(page,"Escape")
        visible(page,"[Services]")
        time.sleep(1.05)
        press(page,"m")
        visible(page,"Buyback")
        press(page,"w")
        visible(page,"Compare for "+state()["company"]["members"][0]["name"])
        for wearer in [state()["company"]["members"][1]["name"],founder,state()["company"]["members"][0]["name"]]:
            time.sleep(1.05)
            press(page,"w")
            visible(page,"Compare for "+wearer)
        press(page,"Escape")
        visible(page,"[Services]")
        time.sleep(1.05)
        press(page,"g")
        visible(page,"[G] Gear")
        press(page,"g")
        visible(page,"Pit Helmet")
        visible(page,"Pearl brine")
        def compare_helmet():
            press(page,"End")
            for _ in range(12):
                if re.search(r"> [^\n]*Pit Helmet", page.locator("pre").text_content()):
                    break
                press(page,"ArrowUp")
            else:
                raise AssertionError("Loanable helmet missing from the member inventory")
            press(page,"c")
        compare_helmet()
        visible(page,"COMPARE / HEAD")
        press(page,"Enter")
        visible(page,"Equipped Steel Pit Helmet")
        assert any(i["item"]=="helm" and i["worn"]=="Head" for i in state()["company"]["members"][0]["kit"]["stacks"])
        press(page,"Escape")
        visible(page,"The Tin Bell")
        button(page,"Adventure board").click()
        visible(page,"ADVENTURE BOARD")
        press(page,"q")
        press(page,"Enter")
        visible(page,"PREPARE EXPEDITION")
        # Arrange two injured actors to exercise prayer and rescue. Rolls,
        # targets and the battle outcome are still decided by the engine.
        assert sql("""UPDATE play_states SET state=jsonb_set(jsonb_set(jsonb_set(state,'{hero,hp}','1'),
            '{company,members,0,hero,hp}','1'),'{company,members,0,hero,health}','{"wounds":1,"condition":null,"exhausted":false}') RETURNING 1""",normal=True)=="1"
        # A second dose and a full-health, feverish companion leave the
        # encounter setup unchanged after treatment.
        stacks=state()["inventory"]["stacks"]
        slot=next(i for i,s in enumerate(stacks) if s["item"]=="brine" and s["room"] is None)
        amount=stacks[slot]["count"]+1
        assert sql(f"""UPDATE play_states SET state=jsonb_set(jsonb_set(state,
            '{{inventory,stacks,{slot},count}}','{amount}'),
            '{{company,members,1,hero,health}}','{{"wounds":0,"condition":[1,-1],"exhausted":false}}') RETURNING 1""",normal=True)=="1"
        press(page,"d")
        visible(page,"Speak to the crew")
        before=state()
        command("company")
        visible(page,"FORMATION")
        visible(page,"[G] Gear")
        assert "Recruit" not in page.locator("pre").text_content()
        press(page,"g")
        visible(page,"Pit Helmet")
        kit=before["company"]["members"][0]["kit"]["stacks"]
        helmet=next(i for i in kit if i["item"]=="helm")
        press(page,"Home")
        for _ in range(kit.index(helmet)):
            press(page,"ArrowDown")
        press(page,"c")
        visible(page,"COMPARE / HEAD")
        visible(page,"Unequip")
        press(page,"Enter")
        visible(page,"Unequipped Steel Pit Helmet")
        returned=state()
        assert returned["context"]==before["context"]
        assert dict(helmet,worn=None) in returned["inventory"]["stacks"]
        time.sleep(1.05)
        compare_helmet()
        visible(page,"Lend and equip")
        press(page,"Enter")
        visible(page,"Equipped Steel Pit Helmet")
        press(page,"g")
        visible(page,"[G] Gear")
        assert state()==before
        for changed in [True,False]:
            press(page,"r")
            visible(page,"rank?")
            press(page,"Enter")
            visible(page,"Company updated.")
            after=state()
            assert after["context"]==before["context"]
            assert (before["company"]["members"][0]["back"]!=after["company"]["members"][0]["back"])==changed
        press(page,"Escape")
        visible(page,"Speak to the crew")
        print("Field company comparison and reversible rank changes passed",flush=True)
        recipient=before["company"]["members"][1]
        assert recipient["hero"]["hp"]==recipient["hero"]["max_hp"]
        time.sleep(1.05)
        command("use pearl brine on "+recipient["name"])
        visible(page,"Cures Fever")
        visible(page,recipient["name"])
        assert state()==before
        press(page,"Enter")
        visible(page,recipient["name"]+" recovers from Fever.")
        after=state()
        assert brine(after)==brine(before)-1
        assert "health" not in after["company"]["members"][1]["hero"]
        assert after["hero"]==before["hero"]
        press(page,"Escape")
        time.sleep(1.05)
        assert state()["context"]["Dungeon"]["spec"]["quest"]["followup"]
        lead=sql("SELECT state#>>'{company,members,0,name}' FROM play_states",normal=True)
        assert lead
        field=page.get_by_label("Command",exact=True)
        field.fill("effects "+lead)
        press(page,"Enter")
        visible(page,"Wounds")
        press(page,"Enter")
        visible(page,"Saves -1 each")
        press(page,"Escape")
        press(page,"Escape")
        field.fill("lead "+lead)
        press(page,"Enter")
        visible(page,"takes the lead")
        query="SELECT state::text FROM play_states WHERE state->'context' ? 'Dungeon'"
        press(page,"Escape")
        visible(page,"Game menu")
        press(page,"l")
        visible(page,"1/5 active")
        press(page,"Escape")
        visible(page,"Choose a realm")
        before=sql(query,normal=True)
        assert before and "stacks" in before
        restart()
        press(page,"r")
        button(page,"Ashenfall · Available").press("Enter")
        visible(page,"1/5 active")
        press(page,"Enter")
        visible(page,"takes the lead")
        field=page.get_by_label("Command",exact=True)
        field.fill("inventory")
        press(page,"Enter")
        visible(page,"BACKPACK")
        press(page,"j")
        visible(page,"FIELD JOURNAL")
        press(page,"ArrowRight")
        visible(page,"Receipt 1 of 3")
        visible(page,"mint assayer")
        press(page,"ArrowRight")
        visible(page,"Receipt 2 of 3")
        press(page,"ArrowRight")
        visible(page,"Receipt 3 of 3")
        visible(page,"Pit Helmet")
        press(page,"Escape")
        press(page,"Escape")
        assert sql(query,normal=True)==before
        print("Active company, lead and inventory survived realm process restart and authenticated reopen",flush=True)
        press(page,"Escape")
        back=[]
        def onward():
            visible(page,"Exits ")
            exits=next(line for line in page.locator("pre").text_content().splitlines() if "Exits " in line)
            direction=re.search(r"(North|East|South|West)\?",exits)[1]
            back.append({"North":"South","South":"North","West":"East","East":"West"}[direction])
            command(direction)
        onward()
        visible(page,"Salt altar")
        command("secure the alarm wire")
        dm("Nearby foes lose 1 initiative")
        assert any(o["id"]=="alarm_wire" and o["state"]["disabled"]=={"Resolved":"disarm"} for r in state()["context"]["Dungeon"]["rooms"] for o in r["objects"])
        time.sleep(1.05)
        command("pray altar")
        visible(page,"vs DC")
        visible(page,"West?")
        back.append("East")
        command("west")
        visible(page,"wary")
        before = state()
        command("attack 1")
        visible(page,"Their group will fight you")
        press(page,"Escape")
        assert state()==before
        command("attack 1")
        press(page,"y")
        visible(page,"YOUR TURN")
        press(page,"c")
        visible(page,"Wounds")
        press(page,"Escape")
        assert state()["context"]["Dungeon"]["encounter"]["pressure"]==-1
        before=sql(query,normal=True)
        press(page,"Escape")
        visible(page,"Game menu")
        press(page,"l")
        visible(page,"1/5 active")
        press(page,"Escape")
        visible(page,"Choose a realm")
        restart()
        press(page,"r")
        button(page,"Ashenfall · Available").press("Enter")
        visible(page,"1/5 active")
        press(page,"Enter")
        visible(page,"YOUR TURN")
        assert sql(query,normal=True)==before
        assert state()["inventory"]["account"]["consignments"]==consignment
        print("Secured mine, merchant stock and committed patrol survived realm restart",flush=True)
        # Pin the Merciful roll and its derived bonus together. Resume checks
        # each actor against the gear they actually wear.
        snapshot=state()
        weapons=json.loads(Path("content/play/goods/weapons.json").read_text())
        weights={weapon["id"]:weapon["weight"] for weapon in weapons}
        patch="state"
        for index,actor in enumerate([snapshot,*snapshot["company"]["members"]]):
            prefix="" if not index else f"company,members,{index-1},"
            kit="inventory" if not index else "kit"
            stacks=actor[kit]["stacks"]
            main=next(i for i,s in enumerate(stacks) if s["worn"]=="Main")
            weapon=stacks[main]
            assert "roll" not in weapon and not actor["hero"].get("triggers")
            roll=json.dumps(dict(quality="Uncommon",name="Merciful",origin="Mine",
                                 weight=weights[weapon["item"]],premium=1,effects=[[{"On":["Rescue",3]},1]]))
            patch=f"jsonb_set({patch},'{{{prefix}{kit},stacks,{main},roll}}','{roll}')"
            patch=f"""jsonb_set({patch},'{{{prefix}hero,triggers}}','[["Rescue",3]]')"""
        assert sql(f"UPDATE play_states SET state={patch} RETURNING 1",normal=True)=="1"
        seen=set()
        rescued=False
        for _ in range(100):
            snapshot=state()
            battle=snapshot["context"]["Dungeon"]["encounter"]
            seen.add(battle.get("focus",0))
            down=battle.get("founder_down",False) or any(m["down"] for m in battle["allies"])
            press(page,"h" if down else "4")
            visible(page,"RESCUE" if down else "DEFEND")
            press(page,"Enter")
            if down:
                log=state()["context"]["Dungeon"]["encounter"]["log"]
                assert any("Heal" in row[3] for row in log)
                assert any(row[3]=={"Applied":["Ward",3]} for row in log),log
                rescued=True
            if rescued and len(seen)==3:
                break
        assert rescued and len(seen)==3
        print("Companion prayer, manual decisions for all three actors and ally rescue passed",flush=True)

        for _ in range(24):
            if "VICTORY" in page.locator("pre").text_content():
                break
            press(page,"1")
            visible(page,"CHOOSE TARGET")
            press(page,"Enter")
        visible(page,"VICTORY")
        press(page,"i")
        visible(page,"ROOM CACHE")
        press(page,"Escape")
        command("take all")
        visible(page,"You collect")
        for step,direction in enumerate(reversed(back)):
            before_move=state()["context"]["Dungeon"]["position"]
            command(direction)
            assert state()["context"]["Dungeon"]["position"]!=before_move
            if step==0:
                dm("The wire hangs slack.")
                before_repeat=state()
                command("secure alarm wire")
                visible(page,"Already done.")
                assert state()==before_repeat
        command("return")
        visible(page,"forfeit 10 gold bounty")
        press(page,"y")
        if "LEVEL UP · EARNED" in page.locator("pre").text_content():
            press(page,"Escape")
        visible(page,"Withdrew · no bounty")
        returned = state()
        assert returned["record"]["receipt"]["bounty"]==0
        # Returning with a victory refreshes stock even if the quest remains
        # unfinished. Check the new stock survives reopening before purchase.
        refreshed = returned["inventory"]["account"]["consignments"]
        assert refreshed and refreshed != consignment
        item, price = refreshed[0]
        press(page,"Escape")
        visible(page,"Game menu")
        press(page,"l")
        visible(page,"1/5 active")
        assert sql(f"""UPDATE play_states SET state=jsonb_set(state,'{{gold}}',
            to_jsonb((state->>'gold')::bigint+{price})) RETURNING 1""",normal=True)=="1"
        press(page,"Enter")
        visible(page,"The Tin Bell")
        time.sleep(1.05)
        press(page,"m")
        visible(page,"Orla Reed")
        assert state()["inventory"]["account"]["consignments"]==refreshed
        gold=state()["gold"]
        press(page,"Enter")
        visible(page,"Inspect")
        press(page,"3")
        visible(page,"COMPARE /")
        press(page,"Escape")
        press(page,"Enter")
        visible(page,"Inspect")
        press(page,"2")
        visible(page,"BUY?")
        press(page,"Enter")
        visible(page,"COMPARE /")
        visible(page,"BACKPACK")
        bought=state()
        assert bought["gold"]==gold-price
        assert bought["inventory"]["account"].get("consignments",[])==refreshed[1:]
        assert any(s.get("roll")==item["roll"] for s in bought["inventory"]["stacks"])
        print("Refreshed stock survived reopen and the exact selected item transferred once",flush=True)
        press(page,"Escape")
        press(page,"Escape")
        visible(page,"[Services]")
        press(page,"m")
        visible(page,"Orla Reed")
        trade("sell pearl brine")
        press(page,"Escape")
        time.sleep(1.05)
        press(page,"r")
        visible(page,"Restore full HP")
        press(page,"r")
        visible(page,"Rest complete")
        assert "health" not in state()["company"]["members"][0]["hero"]
        press(page,"Escape")
        visible(page,"Game menu")
        press(page,"l")
        visible(page,"1/5 active")
        # Generated low-threat approaches from the board population. Look
        # at the subject, then leave the work unfinished in each family.
        for family,name,seed,stream,level,size,request,sites,direction,subject in [
            ("archive","Nine Locks",5500036552716088033,4354685564936845387,13,5,
             "rota",["loading"],"east","disputed deed"),
            ("glasshouse","The Night Orchard",13748450826460178109,4354685564936845435,1,7,
             "red_dust",["vent","compost","compost_account"],"west","spore vent"),
            ("warren","Bristleburrow",4624277244200424494,4354685564936845447,7,12,
             "all_clear",["survey","timer"],"south","powder keg"),
        ]:
            issue(generated_spec(request, family=family, name=name, seed=seed, level=level,
                                 size=size, sites=sites), stream)
            press(page,"Enter")
            visible(page,"The Tin Bell")
            press(page,"b")
            visible(page,"ADVENTURE BOARD")
            press(page,"q")
            press(page,"Enter")
            visible(page,"PREPARE EXPEDITION")
            press(page,"d")
            visible(page,"Exits ")
            command(direction)
            visible(page,subject)
            if request=="rota":
                before = state()
                command("read disputed deed")
                dm("porter guarding the disputed deed")
                assert state() == before
                command("talk porter")
                dm("Who sent you?")
                command("threaten porter")
                dm("The porter stands aside")
                time.sleep(1.05)
                command("read disputed deed")
                dm("before noon")
            command({"east":"west","west":"east","south":"north"}[direction])
            dm("Back at")
            time.sleep(1.05)
            command("withdraw")
            visible(page,"forfeit 10 gold bounty")
            press(page,"y")
            if "LEVEL UP · EARNED" in page.locator("pre").text_content():
                press(page,"Escape")
            visible(page,"Withdrew · no bounty")
            press(page,"Escape")
            visible(page,"Game menu")
            press(page,"l")
            visible(page,"1/5 active")
            print("Visited",name,"and withdrew after finding",subject,flush=True)
        offer=generated_spec("second_blast", seed=28, sites=["survey","timer","dial","dial_account"],
                             inhabitants=["driller"],
                             name="The Hollow Excavation", level=4, threat=3, size=19, bounty=34)
        issue(offer,84,slot=1)
        press(page,"Enter")
        visible(page,"The Tin Bell")
        press(page,"b")
        visible(page,"ADVENTURE BOARD")
        press(page,"q")
        press(page,"ArrowDown")
        press(page,"Enter")
        visible(page,"PREPARE EXPEDITION")
        press(page,"d")
        visible(page,"Exits ")
        assert state()["context"]["Dungeon"]["spec"]["threat"]==3
        command("south")
        visible(page,"ROUND 01")
        battle=state()["context"]["Dungeon"]["encounter"]
        assert len({f["kind"] for f in battle["foes"]}) >= 2
        screenshot(page,path=secure.OUT/"mixed-patrol.png")
        print("Company victory, cache, withdrawal, sale, recovery and higher threat departure passed",flush=True)
