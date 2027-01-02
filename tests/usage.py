"""AI usage tab (owner's bug, Store version 0.1.15): Claude was connected, but its limits stayed hidden
behind the "See your real limits" screen because Codex wasn't signed in; and "Connect" on Codex led to
a download offer on a PC without Codex. Now: one live account = its bars show; the Store version only
offers a button to OpenAI's page.

Mocked Tauri. Run: python tests/usage.py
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
  window.calls = []; window.events = {}; window.reply = {};
  window.__TAURI__ = {
    event: { listen(name, cb) { events[name] = payload => cb({payload}); } },
    core: { async invoke(cmd, args) { calls.push(cmd); const r = reply[cmd]; if (r && r.no) throw r.no; return r ?? null; } }
  };
"""
SHOW = """([login, codex, found]) => {
  const now = Math.floor(Date.now() / 1000), real = (label, pct, s) => ({ label, pct, real: true, resets_in: s, kind: "", tokens: 0 });
  reply.usage_read = { now, login, codex_login: codex, tools: [
    { id: "claude", name: "Claude Code", found: true, block_tokens: 9e5, week_tokens: 4e6, last_active: now - 20,
      meters: login === "desktop" ? [real("5h", 37, 7800), real("week", 12, 302400)] : [] },
    { id: "codex", name: "Codex", found, block_tokens: 0, week_tokens: 0, last_active: null, meters: [] }] };
  state.settings.limits_ok = true; state.hovering = true; state.tab = "usage"; usage.at = 0; render();
}"""
errors = []
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")

    def tab(login, codex, found=True):
        page = b.new_page(viewport={"width": 700, "height": 300}, device_scale_factor=2)
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.add_init_script(MOCK)
        page.goto(url)
        page.wait_for_timeout(200)
        page.evaluate(SHOW, [login, codex, found])
        page.wait_for_timeout(700)
        return page

    def seen(page):
        return page.evaluate("""() => ({ setup: document.querySelector(".view.usage").classList.contains("setup"),
          rows: [...document.querySelectorAll(".us-row")].map(r => r.dataset.id), vals: [...document.querySelectorAll(".us-val b")].map(x => x.textContent),
          btn: [...document.querySelectorAll(".view.usage .us-link")].map(x => x.textContent),
          dot: document.querySelector(".tabs [data-tab='usage']").classList.contains("needs") })""")

    # 1. Claude live, Codex not signed in: Claude's real numbers show, Codex only has a small button.
    page = tab("desktop", "none")
    assert seen(page) == {"setup": False, "rows": ["claude", "codex"], "vals": ["37%", "12%"], "btn": ["Connect"], "dot": False}, seen(page)

    fits = "s => { const e = document.querySelector(s); return e.scrollWidth <= e.clientWidth; }"
    assert page.evaluate(fits, "[data-id='codex'] .us-sub"), "text next to Connect is cut off"
    page.evaluate("() => showConn('codex', 'failed', 'Install Codex from the page, then try again')")
    assert "Install Codex" in page.inner_text("[data-id='codex'] .us-none")
    assert page.evaluate(fits, "[data-id='codex'] .us-none"), "hint on the row is cut off"
    # 2. No Codex on this PC (usage.rs says found: false): nothing about Codex at all.
    page = tab("desktop", "none", False)
    assert seen(page) == {"setup": False, "rows": ["claude"], "vals": ["37%", "12%"], "btn": [], "dot": False}, seen(page)

    # 3. Nothing live yet: the connect screen, as before.
    page = tab("none", "none")
    s = seen(page)
    assert s["setup"] and s["dot"] and s["btn"] == ["Connect", "Connect"], s
    # 4. Store version, Codex program missing: no size, no download, just the page; the hint fits on its row.
    page.evaluate("""() => { reply.codex_connect = "nocli"; reply.codex_offer = { version: "", size_mb: 0, page: true };
      reply.codex_download = { no: "Install Codex from the page, then try again" }; }""")
    page.click("[data-connect='codex']")
    page.wait_for_timeout(200)
    assert seen(page)["btn"] == ["Connect", "Get Codex"], seen(page)
    assert "isn't on this PC" in page.inner_text("[data-id='codex'] .us-sub")
    page.click("[data-get='codex']")
    page.wait_for_timeout(200)
    assert seen(page)["btn"] == ["Connect", "Try again"], seen(page)
    assert page.evaluate(fits, "[data-id='codex'] .us-sub"), "hint is cut off"

    # 5. The .exe version still shows the size first.
    page = tab("none", "none")
    page.evaluate("""() => { reply.codex_connect = "nocli"; reply.codex_offer = { version: "1", size_mb: 215, page: false }; }""")
    page.click("[data-connect='codex']")
    page.wait_for_timeout(200)
    assert seen(page)["btn"] == ["Connect", "Download · 215 MB"], seen(page)
    b.close()
assert not errors, errors
print("usage tab: ok")
