"""Exercise the shipped catalogue through the real terminal and browser."""
from base64 import b64encode
from html import escape
import os
import re
import select
from pathlib import Path
import time

from support.gallery import terminal_html
from .browser import button, press, screen
from .private import sql
from .provisioning import quick, realm


def exercise_people(page, term, restart, reconnect):
    root = Path(os.environ["XDG_DATA_HOME"]) if os.environ.get("TERMYRA_CAPTURE") == "temporary" else Path.cwd()
    out = root / "artifacts/review/people"
    for directory in (out.parent.parent, out.parent, out):
        if directory.is_symlink():
            raise RuntimeError("Unsafe gallery path")
        directory.mkdir(exist_ok=True)
    if any(p.is_symlink() or not p.is_file() or p.stat().st_nlink != 1 for p in out.iterdir()):
        raise RuntimeError("Unexpected gallery entry")
    gallery = ["""<!doctype html><html lang=en><meta charset=utf-8>
    <meta name=viewport content="width=device-width,initial-scale=1">
    <title>The Tin Bell · Connected review</title><style>
    body{max-width:1200px;margin:auto;padding:2em;background:#10131a;color:#eee;font:16px/1.6 system-ui}
    h1,h2,summary{color:#edc985}h2{margin-top:2em}img{max-width:100%}
    details,pre{overflow:auto}pre{line-height:1.2}summary,button{cursor:pointer}
    button{background:#edc985;color:#10131a;border:0;padding:.5em 1em;font:inherit}
    .replay{background:#090d12;color:#eee;font-size:clamp(11px,1.15vw,16px)}</style>
    <h1>The Tin Bell</h1><p>First meetings on a native terminal, then the same company in Chromium.
    Open each transcript for the complete sequence of connected frames. Open images at full size for the original grid.
    Native images reproduce styled PTY cells. Browser images show the live canvas.</p>"""]
    renderer = page.context.browser.new_page()
    gallery.append("<nav>" + " · ".join(
        f'<a style="color:#95d9da" href="#{key}">{label}</a>'
        for key, label in [("arrival","Arrival"), ("earned","Settlement"), ("ordinary-level","Level two"), ("training","Levels"), ("specialization","Paths"),
                           ("mastery","Mastery"), ("company-earned","Company"), ("level-twenty","Level 20"),
                           ("retrain","Guild"), ("edric","Edric"), ("orla","Orla"), ("mara","Mara"),
                           ("brother","Cael"), ("ysra","Ysra"), ("nett","Nett"),
                           ("service-r","Services"), ("return","Restart"), ("quake","Earthquake"),
                           ("closing","Resolution"), ("aftermath","Later work"), ("office","Mine office"), ("relief","Ward contract"), ("lift","Lift"), ("ration","Water"), ("miren-demand","Miren"),
                           ("tarin-demand","Tarin")]
    ) + "</nav>")
    transcript = []

    def capture(slug, title, native=False, exchange=()):
        if native:
            renderer.set_content('<meta charset=utf-8><body style="margin:0">' + terminal_html(term.screen))
            image = renderer.locator("pre").screenshot()
        else:
            image = page.screenshot()
        (out / (slug + ".png")).write_bytes(image)
        data = b64encode(image).decode()
        gallery.append(f'<h2 id="{slug}">{escape(title)}</h2><a href="data:image/png;base64,{data}" download="{slug}.png">'
                       f'<img alt="{escape(title)}" src="data:image/png;base64,{data}"></a>')
        gallery.extend(f"<p>{escape(line)}</p>" for line in exchange)
        if transcript:
            gallery.append("<details><summary>Connected transcript</summary>")
            gallery.extend(f"<pre>{escape(frame)}</pre>" for frame in transcript)
            gallery.append("</details>")
            transcript.clear()

    def native(key, label):
        os.write(term.master, key)
        term.expect(label, absent=("Waiting for realm",))
        # A terminal redraw can arrive across several PTY reads.
        deadline = time.monotonic() + 5
        while select.select([term.master], [], [], 0.1)[0]:
            term.read()
            assert time.monotonic() < deadline
        frame = term.expect(label)
        transcript.append(f"{key!r}\n{frame}")
        return frame

    def web(key, label):
        press(page, key)
        screen(page, label)
        transcript.append(key + "\n" + page.locator("pre").text_content())

    realm(page, "Ashenfall")
    quick(page, "Neris")
    term.resize_and_wait(40, 120)
    native(b"r", "Neris")
    native(b"\r", "DUNGEON MASTER")
    start = time.monotonic()
    transcript.append("+0.00s\n" + "\n".join(term.screen.display))
    capture("arrival", "First selection · native", True)
    for index in range(2):
        before = term.screen.display.copy()
        while term.screen.display == before:
            assert time.monotonic() - start < 15
            assert select.select([term.master], [], [], 10)[0]
            term.read()
        transcript.append(f"+{time.monotonic()-start:.2f}s\n" + "\n".join(term.screen.display))
        capture(f"arrival-{index}", "Dungeon Master · next passage", True)
    term.expect("Enter the Tin Bell")
    native(b"\r", "Safe location")
    native(b"j", "Arrival")
    capture("arrival-journal", "Journal · first steps", True)
    native(b"\x1b", "[Services]")
    native(b"b", "ADVENTURE BOARD")
    capture("ordinary", "Neris · Before meeting the Lanterns", True)
    native(b"\x1b", "[Services]")
    native(b"\x1b[C", "[People]")
    cast = ["Edric Vale", "Orla Reed", "Mara Venn", "Brother Cael", "Ysra Dain", "Nett"]
    for name in cast:
        term.expect(name)
    capture("house", "People · 120×40", True)
    for name in cast[1:] + ["Elian Voss"]:
        native(b"\x1b[B", "> " + name)
    native(b"\r", "plum stone")
    capture("lanterns", "Elian · Supper with the Grey Lanterns", True)
    native(b"\x1b", "[People]")
    native(b"\x1b[B", "> Brin Tallow")
    native(b"\r", "Stay for supper")
    native(b"2", "The Broken Culvert")
    native(b"1", "Boot leather")
    native(b"1", "Pull the bench")
    native(b"\x1b", "Give them a clear way")
    native(b"1", "glass")
    native(b"1", "At first light")
    capture("quake", "Brin · The earthquake", True)
    native(b"\x1b", "[People]")
    for name in reversed(cast + ["Elian Voss", "Dame Keel"]):
        native(b"\x1b[A", "> " + name)
    meetings = [
        (80, 24, "Come round", b"2", "brown one", b"1", "saddle"),
        (100, 30, "Have you brought", b"2", "Clean hands", b"1", "three dealers"),
        (120, 40, "welcome to sit", b"2", "which goods", b"1", "undyed linen"),
        (160, 48, "Forgive the noise", b"1", "burial verse", b"2", "first two lines"),
        (100, 30, "Hold that buckle", b"1", "came back alone", b"2", "Flat against"),
        (80, 24, "I carry letters", b"1", "wheelwright", b"2", "You see it too"),
    ]
    for i, (w, h, opening, topic, answer, reply, last) in enumerate(meetings):
        term.resize_and_wait(h, w)
        if i:
            native(b"\x1b[B", "> " + cast[i])
        if i == 0:
            term.expect(*cast)
            capture("compact", "People · 80×24", True)
        exchange = []
        body = []
        steps = [(b"\r", opening), (topic, answer), (reply, last)]
        if cast[i] == "Ysra Dain":
            steps.insert(1, (b"3", "out again"))
        for key, expected in steps:
            if exchange:
                number = key.decode() + ". "
                line = next(row for row in body if row.removeprefix("> ").startswith(number))
                exchange.append("You · " + line.removeprefix("> ")[len(number):])
            frame = native(key, expected)
            body = [row.split("│")[1].strip() for row in frame.splitlines() if "│" in row]
            if "─" in body:
                body = body[body.index("─")+1:]
            speech = []
            for row in body:
                if not row or row.startswith("> 1."):
                    break
                speech.append(row)
            exchange.append(cast[i] + " · " + " ".join(speech))
        capture(cast[i].split()[0].lower(), f"{cast[i]} · {w}×{h}", True, exchange)
        if i + 1 < len(meetings):
            native(b"\x1b", "[People]")
        time.sleep(1.1)

    button(page, "Neris").press("Enter")
    screen(page, "You see it too")
    page.set_viewport_size({"width": 360, "height": 740})
    web("1", "I did once")
    capture("handoff", "Nett · Cross-client continuation at 360px")
    page.set_viewport_size({"width": 1440, "height": 900})
    web("Escape", "[People]")
    press(page, "/")
    draft = page.get_by_label("Message", exact=True)
    draft.fill("Meet by the stairs")
    press(page, "Escape")
    press(page, "Escape")
    page.set_viewport_size({"width": 360, "height": 740})
    screen(page, "Nett")
    capture("narrow", "People · 360px")
    page.set_viewport_size({"width": 1440, "height": 900})
    services = [
        ("Edric Vale · Innkeeper", "that basket", "r", "Restore full HP"),
        ("Orla Reed · Merchant", "bit of counter", "m", "Buyback"),
        ("Mara Venn · Contract registrar", "three copies", "b", "ADVENTURE BOARD"),
        ("Ysra Dain · Retired adventurer", "Mind the awl", "h", "RECRUITMENT"),
    ]
    for label, greeting, key, panel in services:
        button(page, label).click()
        screen(page, greeting)
        transcript.append(page.locator("pre").text_content())
        web("4", panel)
        capture("service-" + key, label + " · " + panel)
        web("Escape", "[People]")
        screen(page, "> " + label.split(" ·")[0])
        web("Escape", "[Services]")
        web(key, panel)
        if key == "h":
            web("Enter", "Fee 0 g")
            web("Enter", "2/4 active")
        web("Escape", "[Services]")
        web("ArrowRight", "[People]")
        time.sleep(1.1)
    press(page, "/")
    assert draft.input_value() == "Meet by the stairs"
    press(page, "Escape")
    press(page, "Escape")
    button(page, services[-1][0]).click()
    screen(page, "Bring your friend")
    web("2", "Depends")
    web("1", "counting heads")
    capture("company", "Ysra · After recruitment")
    web("Escape", "[People]")
    button(page, "Brother Cael · Travelling priest").click()
    screen(page, "Come and sit")
    web("1", "burial verse")
    web("2", "first two lines")
    web("1", "extra syllable")
    page.set_viewport_size({"width": 360, "height": 600})
    screen(page, re.compile(r"PgUp/Dn +[0-9]+-[0-9]+/[0-9]+"))
    response = re.compile(r"extra[\s│║█]+syllable")
    for _ in range(12):
        if "grins." in page.locator("pre").text_content():
            break
        web("PageDown", "PgUp/Dn")
    screen(page, "grins.")
    web("PageUp", "Once more?")
    web("PageDown", response)
    capture("song", "Cael · Bard response and earlier conversation")
    question = button(page, "1. What are you singing these days?")
    bounds = question.bounding_box()
    short = button(page, "2. Which parishes do you visit?").bounding_box()
    assert bounds and short and bounds["height"] > 1.9 * short["height"]
    question.click(position={"x": 12, "y": bounds["height"] - 3})
    screen(page, "Can you sing it their way?")
    page.set_viewport_size({"width": 1440, "height": 900})
    web("Escape", "[People]")
    button(page, "Nett · Goblin courier · Visiting").click()
    screen(page, "elbows")
    web("4", "fourth one sings")
    capture("stair", "Nett · After meeting Edric")
    web("Escape", "[People]")
    web("Escape", "[Services]")
    web("Escape", "Game menu")
    web("l", "1/5 active")
    web("Escape", "Choose a realm")
    query = "SELECT state->'story' FROM play_states"
    prior = sql(query, normal=True)
    assert prior
    restart()
    press(page, "r")
    realm(page, "Ashenfall")
    button(page, "Neris").press("Enter")
    screen(page, "The Tin Bell")
    assert sql(query, normal=True) == prior
    transcript.clear()
    web("ArrowRight", "[People]")
    web("Enter", "that basket")
    web("1", "frost")
    web("1", "End of shift")
    web("1", "little girl")
    capture("return", "Edric · After realm restart")
    web("Escape", "[People]")

    def meet(name, text):
        button(page, name).click(timeout=5000)
        screen(page, text)
        transcript.append(page.locator("pre").text_content())

    def command(value, text):
        field = page.get_by_label("Command", exact=True)
        field.fill(value, timeout=5000)
        field.press("Enter")
        screen(page, text)
        transcript.append(value + "\n" + page.locator("pre").text_content())

    def descend(title, objective, start, east):
        web("Escape", "[Services]")
        web("b", title)
        web("s", title)
        web("Enter", objective)
        web("d", start)
        command("east", east)

    def resume():
        web("Escape", "PEOPLE")
        press(page, "Escape")

    def timed(slug, title):
        start = time.monotonic()
        last = ""
        while time.monotonic() - start < 2.2:
            frame = page.locator("pre").text_content()
            if frame != last:
                transcript.append(f"+{time.monotonic()-start:.2f}s\n"+frame)
                last = frame
            page.wait_for_timeout(70)
        capture(slug, title)

    def settle(slug, advance=False, conversation=True):
        if conversation:
            resume()
        command("return", "Return for")
        press(page,"y")
        if slug == "crossing":
            screen(page,"DUNGEON MASTER")
            capture("closing", "Neris · The Second Closing")
            web("x", "LEVEL UP · EARNED")
        if "LEVEL UP · EARNED" in page.locator("pre").text_content():
            timed("earned" if advance else "earned-" + slug, "Earned through settlement")
            if advance:
                web("Enter", "ADVANCEMENT")
                timed("ordinary-level", "Tarin · training after settlement")
                assert "[Enter] Apply" in page.locator("pre").text_content()
                web("Enter", "TRAINING COMPLETE")
                timed("ordinary-result", "Tarin · earned level two")
                web("Enter", "Safe location")
            else:
                web("Escape", "The Tin Bell")
        else:
            assert not advance, "Expected settlement to earn the second level"
        screen(page,"The Tin Bell")
        web("ArrowRight", "[People]")

    def request(*, history=False):
        meet("Elian Voss", "What do you need")
        if history:
            screen(page, "Avarren silver")
            capture("coin", "Elian · Three nights later")
            web("6", re.compile(r"red[\s│║█]+chalk"))
            web("7", "hammer")
            web("1", "boat home")
        web("2", "Let’s see who")
        web("1", "Mara can put")

    request(history=True)
    web("Escape", "[People]")
    meet(services[2][0], "Show Mara")
    web("5", "hospital sundries")
    web("1", "both copies")
    capture("public", "Mara · Public relief")
    web("Escape", "[People]")
    descend("The pump stairs", "Find Sella", "Pump stairs", "Split main")
    command("talk to Perrin", "mine clerk")
    web("1", "Names going")
    resume()
    command("east", "Lower ward")
    command("talk to Sella", "stool")
    # Rejoin at an unanswered choice. Neither the conversation cursor nor
    # committed game state may advance across a real socket loss.
    saved = "SELECT state::text FROM play_states"
    prior = sql(saved, normal=True)
    restart()
    screen(page, "LAST SEEN")
    web("r", "Available")
    realm(page, "Ashenfall")
    button(page, "Neris").press("Enter")
    screen(page, "stool")
    assert sql(saved, normal=True) == prior
    web("1", "first in his book")
    capture("lift", "The driver and the freight lift")
    resume()
    screen(page, "Resumed at Lower ward")
    settle("ward", conversation=False)
    meet("Elian Voss", "Sit down first")
    web("1", "next cart")
    capture("account", "Elian · The price of a public route")
    web("Escape", "[People]")
    web("Escape", "[Services]")
    web("b", "ADVENTURE BOARD")
    web("End", "Harrowden mine office")
    capture("office", "Neris · Registered freight and mine work")
    web("Escape", "[Services]")
    web("ArrowRight", "[People]")

    # Neris continues naturally from creation. No changes to saved state.
    def road(title, invitation, brief, objective, entry, steps, answer):
        meet("Linn Vale · Visiting", invitation)
        web("1", brief)
        web("Escape", "[People]")
        web("Escape", "[Services]")
        web("b", title)
        web("s", title)
        web("Enter", objective)
        web("d", entry)
        for action, observation in steps:
            command(action, observation)
        web("1", answer)
        capture("road-" + entry.split()[0].lower(), title)
        settle(entry.split()[0].lower())

    road("The return duct", "return duct", "rescue line", "fan plate", "Salt steps", [
        ("east", "Vane spindle"), ("read plate", "Reverse the vanes"),
        ("north", "Return duct"), ("south", "Vane spindle"),
        ("east", "Hoist platform"), ("east", "Windlass"),
        ("talk to Hal Pike", "spare cable")], "brass heel")
    meet("Brin Tallow · Visiting", "How did Elian")
    web("1", "You were limping")
    capture("reunion", "Brin and Elian · Back at the Bell")
    web("1", "price of boots")
    web("Escape", "[People]")

    def choose_relief():
        # Both clients see an available Take action on the appointment seals.
        # Neither bulk command may make the decision. Commit a different choice
        # on the terminal and verify the saved outcome on browser re-entry.
        nonlocal term
        prior = sql(saved, normal=True)
        command("take all", "No loose loot fits")
        assert sql(saved, normal=True) == prior
        press(page, "Escape")
        web("Escape", "Game menu")
        web("l", "1/5 active")
        term = reconnect()
        term.resize_and_wait(40, 120)
        native(b"1", "1/5 active")
        native(b"\r", "Keeper’s desk")
        native(b"get all\r", "No loose loot fits")
        assert sql(saved, normal=True) == prior
        native(b"secure staggered relief\r", "Sen clears")
        capture("native-relief", "Keeper’s desk · Explicit decision", True)
        native(b"\x1b", "Game menu")
        native(b"l", "1/5 active")
        native(b"\x1b", "Choose a realm")
        committed = sql(saved, normal=True)
        assert sql("""SELECT (state#>'{story,decisions}' ? 'sen')
                     AND NOT (state#>'{story,decisions}' ? 'local') FROM play_states""",
                   normal=True) == "t"
        button(page, "Neris").press("Enter")
        screen(page, "Keeper’s desk")
        assert sql(saved, normal=True) == committed

    def field(title, objective, entry, steps, slug):
        web("Escape", "[Services]")
        web("b", "ADVENTURE BOARD")
        web("s", title)
        web("Enter", objective)
        web("d", entry)
        if slug == "bread":
            screen(page, "daylight")
            capture("gardens", "The Glass Gardens · Mirror wells")
        for action, observation in steps:
            command(action, observation)
            if action == "talk to Sen":
                web("2", "grandad")
                web("2", "gran was")
                capture("mill", "The mill family · Sen’s desk")
                resume()
                choose_relief()
        settle(slug, conversation=False)

    field("The Bread Gardens", "Cool the shutters", "Mirror wells", [
        ("close brass shutters", "Steam clears"), ("east", "Hot terrace"),
        ("open dark strip", "Little hooves"), ("south", "Shade bed"),
        ("east", "Nursery"), ("pull nursery stop", "seed trays"), ("east", "Communal oven")], "bread")
    field("The Long Descent", "Spend the timber", "Landing 17", [
        ("east", "Bridge head"), ("pull rope bridge", "far end catches"),
        ("north", "Rope bridge"), ("east", "Balcony 17"), ("east", "Landing 18"),
        ("south", "Far landing"), ("secure survey line", "knot holds")], "descent")
    field("The First Cart", "turning bay", "Turning bay", [
        ("move hand loads", "porters form"), ("east", "Mine yard"),
        ("move stranded wagon", "Neighbours chalk"), ("south", "Ward receiving"),
        ("help unloading crew", "last ounce")], "cart")
    road("Washing day", "burial court", "daughters", "Orin", "Boat hook", [
        ("south", "Visiting stalls"), ("read family tile", "Seven winters"),
        ("east", "Flooded court"), ("east", "Decrees arch"),
        ("read order", "All expired"), ("west", "Flooded court"),
        ("north", "Court ferry"), ("talk to Siv Fell", "mourners")], "dry loft")
    field("The House of Rest", "Follow the hot", "Hired dining", [
        ("east", "Steam laundry"), ("north", "Rinsing room"),
        ("disarm rinse bell", "fall still"), ("east", "Press"),
        ("disarm press bell", "exhausted hands"), ("east", "Release chamber"),
        ("free laundry hand", "puts them on")], "funeral")
    road("The lifting house", "pump hand", "thousand kitchens", "Hear Orin", "Intake", [
        ("west", "Test valve"), ("read gauge", "Bypass holds"),
        ("south", "Header tank"), ("east", "Bucket walk"),
        ("south", "Tread wheel"), ("talk to Orin", "lift brought")], "outside")
    field("The Silent District", "Prime the drive", "Empty cistern", [
        ("east", "High bath"), ("open priming cock", "Air coughs"),
        ("east", "Wooden drive"), ("help bath households", "carpenter brings")], "bath")
    field("The Evacuation Road", "Remove a wagon", "Abandoned queue", [
        ("east", "Examination couches"), ("move wagon wheel", "wagon sinks"),
        ("pull wagon axle", "wood crumbles"), ("east", "Guard walk"),
        ("north", "Drainage lip"), ("west", "Counting post"),
        ("help return lane", "about the queue")], "queue")
    road("The noon muster", "gate records", "Betrayal", "sealed orders", "Clock tower", [
        ("north", "Muster stair"), ("read tally", "waiting on the lower"),
        ("west", "Outer guardroom"), ("read orders", "Close Lime"),
        ("east", "Muster stair"), ("east", "Examining room"),
        ("read returns", "All clear"), ("north", "Public benches"),
        ("talk to Marshal Olt", "sister says")], "protect them")
    field("The Price of Witness", "Get the family", "Ferry stairs", [
        ("east", "Riverside houses"), ("move decoy boat", "search party"),
        ("north", "Chapel steps"), ("open chapel doors", "sound of a choir"),
        ("west", "Ferry wharf")], "witness")
    road("The red wash", "toll road", "Two women", "laundry tags", "Upper toll", [
        ("south", "Rope sheds"), ("east", "Chapel yard"),
        ("north", "Boiling yard"), ("read tags", "Boil apart"),
        ("south", "Chapel yard"), ("east", "Cordon"),
        ("talk to Nell Vey", "sister washed")], "soup")
    field("The Falling Ward", "Send the lift", "Lower flight", [
        ("pull bed cradle", "Sella rides"), ("east", "Rail break"),
        ("pull last rail", "pump crashes"), ("south", "Side bore"),
        ("east", "Ward main"), ("repair flour mill", "mill turns")], "fall")
    field("The Keeper of Vacancies", "Catch the counterweight", "Dispatch chains", [
        ("repair counterweight", "chain stops"), ("east", "Keeper’s desk"),
        ("north", "Vacant station"), ("help living shift", "gauge holds"),
        ("south", "Keeper’s desk"), ("talk to Sen", "mill family")], "keeper")
    road("The last shift", "last shift", "foundations", "brake settings", "Turnstile", [
        ("east", "Granary"), ("read board", "Nine days"),
        ("north", "Staging floor"), ("west", "Engine bed"),
        ("read settings", "One tooth"), ("east", "Staging floor"),
        ("east", "Pin store"), ("north", "Brake cabin"),
        ("talk to Tern Moss", "water points")], "inner pins")
    meet("Linn Vale · Visiting", "Call the delegates")
    web("1", "half of the brake pin")
    web("1", "Send the pin back")
    web("1", "the runner your word")
    web("Escape", "[People]")
    field("The Crossing", "Carry out the mandate", "Staging floor", [
        ("secure bearer position", "woman sets"), ("east", "Engine gallery"),
        ("east", "Freight bend"), ("read half pin", "teeth mesh"),
        ("west", "Engine gallery"), ("south", "Maintenance stair"),
        ("free maintenance party", "fitter comes"), ("secure inner pins", "last coil"),
        ("north", "Engine gallery"), ("east", "Freight bend"), ("east", "Dispatch junction"),
        ("north", "Outer gate"), ("pull signal rope", "Tern pulls")], "crossing")
    web("Escape", "[Services]")
    web("b", "ADVENTURE BOARD")
    web("End", "Seal watch")
    capture("aftermath", "Work after the crossing")
    web("Escape", "[Services]")
    web("Escape", "Game menu")
    web("l", "1/5 active")
    quick(page, "Jorel")
    button(page, "Jorel").press("Enter")
    screen(page, "DUNGEON MASTER")
    page.set_viewport_size({"width": 420, "height": 850})
    screen(page, "DUNGEON MASTER")
    capture("arrival-narrow", "Jorel · narrow browser")
    page.set_viewport_size({"width": 1440, "height": 900})
    web("x", "Safe location")
    web("ArrowRight", "[People]")
    web("Enter", "Come round")
    assert sql("SELECT count(DISTINCT state#>'{story,met}') FROM play_states",normal=True) == "2"
    web("Escape", "[People]")
    web("Escape", "[Services]")
    web("h", "RECRUITMENT")
    web("Enter", "Fee 0 g")
    web("Enter", "2/4 active")
    web("Escape", "[Services]")
    web("Escape", "Game menu")
    web("l", "2/5 active")
    # Only the earned XP and purse are arranged. Choose and commit through the client.
    assert sql("""UPDATE play_states s SET state=jsonb_set(jsonb_set(
      jsonb_set(state,'{xp}','3885'),'{gold}','120'),'{company,members,0,xp}','60')
      FROM characters c WHERE c.id=s.character_id AND c.realm=s.realm AND c.owner=s.owner
      AND c.creation->'draft'->>'name'='Jorel' RETURNING 1""",normal=True) == "1"
    button(page,"Jorel").press("Enter")
    screen(page,"Safe location")
    web("l", "LEVEL UP · EARNED")
    capture("company-earned", "Two members ready at the Tin Bell")
    web("Enter", "ADVANCEMENT")
    timed("training", "Jorel · training")
    for level in range(3,6):
        web("ArrowDown", f"→ {level} ")
    timed("specialization", "Jorel · specialization")
    web("]", "ADVANCEMENT")
    screen(page,"2 / 3")
    web("ArrowDown","→ 6 ")
    timed("mastery", "Jorel · mastery")
    page.set_viewport_size({"width": 420, "height": 850})
    screen(page, "ADVANCEMENT")
    web("PageDown", "ADVANCEMENT")
    capture("mastery-narrow", "Mastery · narrow browser")
    page.set_viewport_size({"width": 1440, "height": 900})
    web("End","→ 20 ")
    timed("capstone", "Jorel · capstone")
    web("Enter","Confirm all")
    web("Escape","ADVANCEMENT")
    web("Enter","Confirm all")
    web("Enter","TRAINING COMPLETE")
    timed("level-twenty", "Jorel · level-twenty")
    web("Enter", "LEVEL UP · EARNED")
    web("Enter", "ADVANCEMENT")
    timed("companion", "Companion · level two")
    assert "[Enter] Apply" in page.locator("pre").text_content()
    web("Enter", "TRAINING COMPLETE")
    web("x", "TRAINING COMPLETE")
    web("Enter", "Safe location")
    web("ArrowRight","[People]")
    meet(services[-1][0],"Hold that buckle")
    web("5","RETRAIN")
    capture("retrain","Guild retraining · review")
    web("Escape","Safe location")
    def purse():
        return sql("""SELECT state->>'gold' FROM play_states s JOIN characters c
                   ON c.id=s.character_id AND c.realm=s.realm AND c.owner=s.owner
                   WHERE c.creation->'draft'->>'name'='Jorel'""", normal=True)

    assert purse() == "120"
    for fee in [0, 60]:
        time.sleep(1.1)
        if "[People]" not in page.locator("pre").text_content():
            web("ArrowRight", "[People]")
        meet(services[-1][0], "Bring your friend")
        web("5", f"RETRAIN · {fee} gold")
        web("x", "RETRAIN")
        web("End", "→ 20 ")
        web("x", "RETRAIN")
        web("Enter", "Confirm all")
        capture(f"guild-{fee}", f"Guild · confirm {fee} gold")
        web("Enter", "TRAINING COMPLETE")
        web("x", "TRAINING COMPLETE")
        web("Enter", "Safe location")
        assert purse() == str(120 - fee)
    if "[People]" in page.locator("pre").text_content():
        web("Escape","[Services]")
    web("Escape","Game menu")
    web("l","2/5 active")

    for hero, choice, outcome, cost, result in [
        ("Miren", "1", "Paid in full", "miss the coach", "ticket in half"),
        ("Tarin", "3", "first watch", "place on the coach", "grease"),
    ]:
        quick(page, hero, warlock=True)
        button(page, hero).press("Enter")
        screen(page, "DUNGEON MASTER")
        web("x", "Safe location")
        # Set only the initial check stream on the new disposable character.
        # The real resolver applies the founder's skills and the authored DC.
        if hero == "Miren":
            assert sql("""UPDATE play_states SET state=jsonb_set(state,'{story,checks}','3')
                         WHERE revision=1 RETURNING 1""",normal=True) == "1"
        web("ArrowRight", "[People]")
        meet("Elian Voss", "plum stone")
        web("Escape", "[People]")
        meet("Brin Tallow · Visiting", "Stay for supper")
        web("2", "The Broken Culvert")
        web("1", "Boot leather")
        web("1", "Pull the bench")
        web("1", "glass")
        web("1", "At first light")
        web("Escape", "[People]")
        if hero == "Tarin":
            request()
            web("1", "pump stairs")
            web("Escape", "[People]")
            descend("The pump stairs", "Find Sella", "Pump stairs", "Split main")
            command("east", "Lower ward")
            command("talk to Sella", "stool")
            web("1", "One jug")
            web("1", "own jug")
            capture("ration", "Without the convoy · The ward’s water")
            settle("ration")
            meet("Elian Voss", "Sit down first")
            web("1", "barrels")
            web("Escape", "[People]")
            meet("Elian Voss", "brass heels")
            web("1", "last bottle")
            capture("medicine", "Tarin · A request from Elian")
            web("1", "alive")
            web("Escape", "[People]")
            web("Escape", "[Services]")
            web("b", "ADVENTURE BOARD")
            web("End", "Elian Voss")
            page.set_viewport_size({"width": 420, "height": 850})
            screen(page, "Elian Voss")
            capture("relief", "Tarin · Medicine for the ward")
            page.set_viewport_size({"width": 1440, "height": 900})
            web("Escape", "[Services]")
            web("ArrowRight", "[People]")
        meet("Your patron · Visiting", "Fetch me")
        web("2", "pay desk")
        web("Escape", "[People]")
        descend("The night book", "Read the brass", "Wage gate", "Pay desk")
        command("read index", "On default")
        command("take all", "You collect")
        command("talk to Iven Marr", "drawer")
        web("1", "Mother signed")
        if hero == "Miren":
            web("2", "Failure")
            screen(page, "Feel the impression")
            capture("margin", "Miren · Failed investigation and another way to read the seal")
        web("1", "two halves")
        if hero == "Tarin":
            page.set_viewport_size({"width": 360, "height": 740})
            screen(page, "spanner")
        capture(hero.lower() + "-seal", hero + " · The seal")
        page.set_viewport_size({"width": 1440, "height": 900})
        settle(hero.lower(), advance=hero == "Tarin")
        meet("Your patron · Visiting", "surety")
        web(choice, outcome)
        web("Escape", "[People]")
        meet("Iven Marr · Visiting", cost)
        capture(hero.lower() + "-demand", hero + " · The levy")
        web("1", result)
        capture(hero.lower() + "-watch", hero + " · Who pays")
        web("Escape", "[People]")
        web("Escape", "[Services]")
        web("Escape", "Game menu")
        web("l", "/5 active")
    web("Escape", "Choose a realm")
    restart()
    term = reconnect()
    term.resize_and_wait(32, 110)
    native(b"1", "4/5 active")
    def board_text(frame):
        # The contract wraps separately from the readiness column.
        lines = (line.split("│")[1] if "│" in line else line for line in frame.splitlines())
        return " ".join(" ".join(lines).split())

    seen = set()
    for index in range(4):
        native(b"\x1b[H" + b"\x1b[B" * index, "4/5 active")
        native(b"\r", "The Tin Bell")
        native(b"b", "ADVENTURE BOARD")
        frame = native(b"\x1b[F", "ADVENTURE BOARD")
        if "Seal watch" in board_text(frame):
            seen.add("seal")
            capture("native-seal", "After restart · Seal watch", True)
            frame = native(b"\x1b[A", "Harrowden")
        for key, text in [("office", "Harrowden mine office"), ("relief", "Elian Voss")]:
            if text in board_text(frame):
                seen.add(key)
                term.resize_and_wait(24, 80)
                compact = term.expect("ADVENTURE BOARD")
                assert text in board_text(compact), compact
                capture("native-" + key, "After restart · " + text + " · 80×24", True)
                term.resize_and_wait(32, 110)
        native(b"\x1b", "[Services]")
        native(b"\x1b", "Game menu")
        native(b"l", "4/5 active")
    assert seen == {"office", "relief", "seal"}, seen
    press(page, "r")
    realm(page, "Blackmarsh")
    screen(page, "No active characters")
    quick(page, "Neris")
    button(page, "Neris").press("Enter")
    screen(page, "DUNGEON MASTER")
    web("x", "Safe location")
    web("ArrowRight", "[People]")
    web("Enter", "Come round")
    # Reuse the escaped connected frames. Keep transcripts available without JavaScript.
    gallery.append(r"""<script>
    const opening = [];
    for (const title of document.querySelectorAll("h2")) {
        const native = ["arrival", "arrival-0", "arrival-1"].includes(title.id);
        const frames = native ? opening : [];
        for (let node = title.nextElementSibling; node && node.tagName !== "H2"; node = node.nextElementSibling) {
            for (const frame of node.querySelectorAll("pre")) {
                const stamp = /^\+([0-9.]+)s\n/.exec(frame.textContent);
                if (stamp) frames.push([Number(stamp[1]), frame.textContent]);
            }
        }
        if (frames.length < 2 || (native && title.id !== "arrival-1")) continue;
        const button = document.createElement("button");
        button.textContent = "Replay timed frames";
        const screen = document.createElement("pre");
        screen.className = "replay";
        const anchor = native ? document.getElementById("arrival") : title;
        anchor.after(button, screen);
        button.onclick = () => {
            button.disabled = true;
            for (const [time, text] of frames) setTimeout(() => {
                screen.textContent = text;
                if (text === frames.at(-1)[1]) button.disabled = false;
            }, time * 1000);
        };
    }
    </script>""")
    (out / "index.html").write_text("".join(gallery) + "</html>", encoding="utf-8")
