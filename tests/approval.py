"""The approval card when the mouse comes to answer it (owner's bug, 0.1.13): it popped out of the
closed notch, then turned into the last open tab (Agents, AI usage) under the mouse, and after
Allow that tab stayed open. Now: the card stays, and the notch closes after the answer.

Mocked Tauri (records invoke calls). Run: python tests/approval.py
"""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from shutil import which
from threading import Thread

from playwright.sync_api import sync_playwright


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


root = Path(__file__).resolve().parents[1] / "src"
server = ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=root))
Thread(target=server.serve_forever, daemon=True).start()
url = f"http://127.0.0.1:{server.server_port}/index.html"

MOCK = """
  window.calls = [];
  window.events = {};
  window.__TAURI__ = {
    event: { listen(name, cb) { events[name] = payload => cb({payload}); } },
    core: { async invoke(cmd, args) { calls.push([cmd, args]); return null; } }
  };
"""
SETUP = """tab => {
  const t = Date.now();
  window.shown = []; // every look the notch had, in order
  new MutationObserver(() => shown.at(-1) !== lastMode && shown.push(lastMode)).observe(document.querySelector("#notch"), { attributes: true });
  window.ask = (id, key = "Codex:a") => events.approval({ id, key, agent: "Codex", project: "app", tool: "Bash",
    summary: "Run: cargo test " + id, can_always: true, can_edits: false });
  events.agents([{ key: "Codex:a", agent: "Codex", folder: "app", prompt: "fix it", step: "Run: cargo test", steps: [],
    state: "waiting", since: t - 9000, until: 0, updated: t, wait_until: t + 300000, added: 0, removed: 0, queued: [],
    hold_until: 0, wake_until: 0, ask: null, tokens: 0, context_max: 0, plan_done: 0, plan_total: 0, answer: "" }]);
  state.tab = tab; render();
}"""
errors = []
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")

    def fresh(tab):
        page = b.new_page(viewport={"width": 700, "height": 300})
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.add_init_script(MOCK)
        page.goto(url)
        page.wait_for_timeout(200)
        page.evaluate(SETUP, tab)
        return page

    def look(page):
        return page.evaluate("mode()")

    def hover(page, inside, wait=350):
        page.evaluate("v => events.hover(v)", inside)
        page.wait_for_timeout(wait)

    # "line" = the closed notch (default settings, nothing playing)
    answers = "calls.filter(c => c[0] === 'resolve_approval').map(c => [c[1].id, c[1].decision])"

    # 1. closed notch, last tab = Agents / AI usage / Home: the card stays under the mouse, Allow closes
    for tab in ["agents", "usage", "home"]:
        for button in ["allow", "deny", "always", "terminal"]:
            page = fresh(tab)
            page.evaluate("ask(1)")
            assert look(page) == "approval"
            hover(page, True, 500)
            assert look(page) == "approval", (tab, "the card changed under the mouse")
            page.click(f'.view.ask [data-decision="{button}"]')
            assert page.evaluate(answers) == [[1, button]]
            assert look(page) == "line", (tab, button, look(page))
            # the pill is small now, so Rust says "mouse left"; music/clock redraws must not flash the tab
            page.evaluate("() => { events.hover(false); render(); }")
            page.wait_for_timeout(100)
            page.evaluate("render()")
            page.wait_for_timeout(300)
            assert page.evaluate("shown") == ["approval", "line"], (tab, page.evaluate("shown"))
            hover(page, True)  # a new visit opens the notch as always
            assert look(page) == tab
            page.close()

    # 2. a fast click, before the notch noticed the mouse
    page = fresh("agents")
    page.evaluate("ask(1)")
    page.evaluate("events.hover(true)")
    page.click('.view.ask [data-decision="allow"]')
    page.wait_for_timeout(300)
    assert look(page) == "line"
    page.close()

    # 3. two requests: both are answered on the card, then it closes
    page = fresh("agents")
    page.evaluate("() => { ask(1); ask(2); }")
    hover(page, True)
    page.click('.view.ask [data-decision="allow"]')
    assert look(page) == "approval"
    page.click('.view.ask [data-decision="deny"]')
    assert look(page) == "line" and page.evaluate(answers) == [[1, "allow"], [2, "deny"]]
    page.close()

    # 4. answered in the terminal (or ran out) while the mouse is on the card, or just left it
    for leave in [False, True]:
        page = fresh("usage")
        page.evaluate("ask(1)")
        hover(page, True)
        if leave:
            hover(page, False, 0)
        page.evaluate("events['approval-closed'](1)")
        assert look(page) == "line", leave
        hover(page, False)
        hover(page, True)
        assert look(page) == "usage", leave
        page.close()

    # 5. the Agents tab was open already: Allow sits in its block and the tab stays
    page = fresh("agents")
    hover(page, True)
    assert look(page) == "agents"
    page.evaluate("ask(1)")
    assert look(page) == "agents"
    page.click(".ag-dec.allow")
    assert look(page) == "agents" and page.evaluate(answers) == [[1, "allow"]]
    # ... but once the mouse has left, the card pops up and then stays a card
    page.evaluate("ask(2)")
    hover(page, False)
    assert look(page) == "approval"
    hover(page, True)
    assert look(page) == "approval"
    page.close()

    # 6. another tab was open: the card covers it, and after the answer you are back there
    page = fresh("usage")
    hover(page, True)
    page.evaluate("ask(1)")
    assert look(page) == "approval"
    page.click('.view.ask [data-decision="allow"]')
    assert look(page) == "usage"
    page.close()
    b.close()

assert not errors, errors
print("approval ok")
