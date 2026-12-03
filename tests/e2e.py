"""End-to-end test of the Planst frontend (with the Tauri mock), in headless Chrome.

Playwright's default locale is en-US, so the interface starts in English. The last step
switches Settings > Language to Portuguese and checks that a label changed.
"""
import os, re, subprocess, sys, time
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
FRONT = str(ROOT / "frontend")
SHOTS = str(ROOT / "tests" / "shots")
os.makedirs(SHOTS, exist_ok=True)
srv = subprocess.Popen([sys.executable, "-m", "http.server", "8765", "--directory", FRONT],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(1)
errors = []
steps = []

def step(name, fn):
    try:
        fn()
        steps.append(f"ok   {name}")
    except Exception as e:  # noqa
        steps.append(f"FAIL {name}: {str(e).splitlines()[0][:160]}")

try:
    with sync_playwright() as p:
        b = p.chromium.launch(executable_path=os.environ.get("CHROME") or None)
        ctx = b.new_context(viewport={"width": 1440, "height": 900}, locale="en-US")
        pg = ctx.new_page()
        pg.on("console", lambda m: m.type in ("error", "warning") and errors.append(f"{m.type}: {m.text}"))
        pg.on("pageerror", lambda e: errors.append(f"pageerror: {e}"))
        pg.goto("http://localhost:8765/")
        pg.wait_for_timeout(800)
        step("home", lambda: pg.screenshot(path=f"{SHOTS}/home.png"))
        step("new notebook", lambda: pg.get_by_role("button", name="New notebook").first.click())
        pg.wait_for_timeout(500)
        step("empty state", lambda: pg.screenshot(path=f"{SHOTS}/empty.png"))
        step("add source", lambda: pg.get_by_role("button", name="Add sources", exact=True).click())
        pg.wait_for_timeout(4000)
        step("overview", lambda: pg.get_by_text("Overview", exact=True).first.wait_for(timeout=8000))
        pg.screenshot(path=f"{SHOTS}/notebook.png")
        def ask():
            pg.fill("#input", "Where does the Calvin cycle happen?")
            pg.keyboard.press("Enter")
            pg.wait_for_timeout(4000)
        step("question", ask)
        step("follow-up chips", lambda: pg.locator(".chip[data-q]").first.wait_for(timeout=2000))
        step("citation opens source", lambda: (pg.locator(".cite").first.click(), pg.wait_for_timeout(500)))
        pg.screenshot(path=f"{SHOTS}/chat.png")
        def gen(label, wait=4500):
            def f():
                pg.locator("#studio-body").get_by_text(label, exact=True).first.click()
                pg.wait_for_timeout(300)
                pg.get_by_role("button", name=re.compile(r"^Generate ")).click()
                pg.wait_for_timeout(wait)
            return f
        step("flashcards", gen("Flashcards"))
        pg.screenshot(path=f"{SHOTS}/flashcards.png")
        step("flip card", lambda: (pg.keyboard.press("Space"), pg.wait_for_timeout(700)))
        pg.screenshot(path=f"{SHOTS}/flashcards-back.png")
        step("missed it", lambda: (pg.get_by_role("button", name="Missed it").click(), pg.wait_for_timeout(300)))
        step("back", lambda: pg.locator("#panel-studio").get_by_role("button", name="Back", exact=True).click())
        step("quiz", gen("Quiz"))
        def answer():
            pg.keyboard.press("2"); pg.wait_for_timeout(400)
        step("answer quiz", answer)
        pg.screenshot(path=f"{SHOTS}/quiz.png")
        step("back 2", lambda: pg.locator("#panel-studio").get_by_role("button", name="Back", exact=True).click())
        step("mind map", gen("Mind map"))
        pg.screenshot(path=f"{SHOTS}/mindmap.png")
        step("back 3", lambda: pg.locator("#panel-studio").get_by_role("button", name="Back", exact=True).click())
        step("study guide", gen("Study guide"))
        pg.screenshot(path=f"{SHOTS}/guide.png")
        def guided():
            pg.get_by_role("tab", name="Guided study").click()
            pg.fill("#input", "Teach me photosynthesis")
            pg.keyboard.press("Enter")
            pg.wait_for_timeout(4500)
            pg.locator(".path").first.wait_for(timeout=2000)
        step("guided study", guided)
        pg.screenshot(path=f"{SHOTS}/guided.png")
        def ask_nb(q):
            pg.fill("#input", q)
            pg.keyboard.press("Enter")
            pg.wait_for_timeout(3000)
        aux_count = lambda: pg.locator(".aux-count").inner_text() if pg.locator(".aux-count").count() else "0"
        def aux_pacing():
            pg.get_by_role("tab", name="Notebook").click()
            pg.wait_for_timeout(300)
            if pg.locator(".reader").count():
                pg.locator("#sources-body").get_by_role("button", name="Back", exact=True).click()
            assert aux_count() == "1", f"first answer should add 1 material, list has {aux_count()}"
            assert pg.locator(".aux-inline").count() >= 1, "no auxiliary materials card in the chat"
            ask_nb("What limits photosynthesis?")
            assert aux_count() == "1", f"a second answer right away must not add more, list has {aux_count()}"
            ask_nb("Any videos or materials to go further?")
            assert aux_count() == "3", f"an explicit request should add the asked items, list has {aux_count()}"
        step("aux materials arrive little by little", aux_pacing)
        def aux_suggest():
            pg.get_by_role("button", name="Suggest more").click()
            pg.wait_for_timeout(2500)
            assert aux_count() == "6", f"suggest more should add 3, list has {aux_count()}"
            assert pg.locator(".aux-item").count() == 5, "the list should show 5 items before Show all"
            pg.get_by_role("button", name="Show all (6)").click()
            assert pg.locator(".aux-item").count() == 6
            pg.locator(".aux-open").first.click()
            pg.wait_for_timeout(200)
            opened = pg.evaluate("window.__opened || []")
            assert opened and opened[0].startswith("https://"), f"nothing opened: {opened}"
        step("aux suggest more and open", aux_suggest)
        pg.screenshot(path=f"{SHOTS}/aux.png")
        def url_source():
            pg.get_by_role("button", name="Add URL").click()
            pg.fill("#src-url", "example.com/photosynthesis")
            pg.get_by_role("dialog").get_by_role("button", name="Add", exact=True).click()
            pg.wait_for_timeout(800)
            pg.locator(".src-id", has_text="F2").wait_for(timeout=3000)
            assert "web page" in pg.locator(".src-item").nth(1).inner_text()
        step("add URL as a source", url_source)
        def video_url():
            pg.get_by_role("button", name="Add URL").click()
            pg.fill("#src-url", "https://www.youtube.com/watch?v=abc123")
            pg.get_by_role("dialog").get_by_role("button", name="Add", exact=True).click()
            pg.wait_for_timeout(300)
            pg.get_by_role("dialog").get_by_role("button", name="Add to materials").click()
            pg.wait_for_timeout(800)
            assert aux_count() == "7", f"the video should go to the materials, list has {aux_count()}"
            assert pg.locator(".src-item").count() == 2, "a video must not become a source"
        step("video URL goes to the materials", video_url)
        pg.screenshot(path=f"{SHOTS}/url-source.png")
        def settings():
            pg.get_by_role("button", name="Settings", exact=True).click()
            pg.wait_for_timeout(400)
            pg.screenshot(path=f"{SHOTS}/settings.png")
            pg.keyboard.press("Escape")
        step("settings", settings)
        def providers():
            pg.get_by_role("button", name="Settings", exact=True).click()
            pg.wait_for_timeout(300)
            sel = pg.locator("#set-provider")
            assert pg.locator("#set-url").count() == 0, "address visible for Claude CLI"
            sel.select_option("ollama")
            pg.locator("#set-url").wait_for(timeout=2000)
            assert pg.locator("#set-url").get_attribute("placeholder") == "http://localhost:11434/v1"
            pg.fill("#set-model", "llama3.2")
            pg.screenshot(path=f"{SHOTS}/settings-ollama.png")
            sel.select_option("gemini")
            pg.locator("#set-key").fill("AIzaFAKEKEY1234")
            sel.select_option("ollama")
            assert pg.input_value("#set-model") == "llama3.2", "Ollama draft lost"
            sel.select_option("gemini")
            assert pg.input_value("#set-key") == "AIzaFAKEKEY1234", "Gemini draft lost"
            sel.select_option("claude-cli")
            assert pg.locator("#set-url").count() == 0
            pg.get_by_role("dialog").get_by_role("button", name="Save", exact=True).click()
            pg.wait_for_timeout(400)
            assert "Claude Code CLI" in pg.inner_text("#conn-text")
        step("switch provider", providers)
        step("persisted", lambda: (pg.reload(), pg.wait_for_timeout(800), pg.get_by_text("Photosynthesis").first.wait_for(timeout=3000)))
        def language():
            pg.get_by_role("button", name="Settings", exact=True).click()
            pg.wait_for_timeout(300)
            assert pg.get_by_role("dialog").get_by_text("Language", exact=True).count() == 1, "Language group missing"
            pg.get_by_role("dialog").get_by_label("Português (Brasil)").check()
            pg.get_by_role("dialog").get_by_role("button", name="Save", exact=True).click()
            # saving a different language reloads the page, now in Portuguese
            pg.get_by_role("heading", name="Seus cadernos").wait_for(timeout=5000)
            assert pg.locator("html").get_attribute("lang") == "pt-BR"
            pg.screenshot(path=f"{SHOTS}/home-pt.png")
        step("language: Português", language)
        b.close()
finally:
    srv.terminate()

print("\n".join(steps))
print("console errors:", len(errors))
for e in errors[:20]:
    print("  ", e[:300])
