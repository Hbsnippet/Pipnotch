"""First start: "Connect your AI agents?" (python tests/welcome.py, needs Playwright + Chromium).
Nothing may be connected before a click, and the card must be gone for good after one."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from shutil import which
from threading import Thread

from playwright.sync_api import expect, sync_playwright


class Quiet(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


root = Path(__file__).resolve().parents[1] / "src"
server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Quiet, directory=root))
Thread(target=server.serve_forever, daemon=True).start()
base = f"http://127.0.0.1:{server.server_port}/"

# A tiny stand-in for the Rust side: remembers every command the page sends.
FAKE = """
  window.calls = []; window.events = {};
  window.__TAURI__ = {
    event: { listen(name, cb) { events[name] = (payload) => cb({ payload }); } },
    core: { async invoke(cmd, args) {
      calls.push([cmd, args]);
      if (cmd === "agents_intro") return FOUND;
      return null;
    } } };
"""
ASKED = "calls.filter(c => c[0] === 'agents_answer').map(c => c[1].connect)"
TOUCHY = ["agents_answer", "agent_hooks_set", "mcp_set", "claude_connect", "codex_connect"]

with sync_playwright() as p:
    browser = p.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")

    def start(found):
        page = browser.new_page(viewport={"width": 560, "height": 260})
        page.errors = []
        page.on("pageerror", lambda e: page.errors.append(str(e)))
        page.add_init_script(FAKE.replace("FOUND", found))
        page.goto(base + "index.html")
        return page

    # No AI tool on this PC: never ask.
    page = start("[]")
    page.wait_for_timeout(300)
    expect(page.locator("#notch.welcome")).to_have_count(0)
    page.close()

    for button, connect in (("Connect", True), ("Not now", False)):
        page = start('["Claude Code", "Codex"]')
        expect(page.locator("#notch.welcome")).to_be_visible()
        expect(page.locator(".wl-small")).to_contain_text("Claude Code and Codex")
        # The mouse coming and going neither closes it nor answers it.
        page.evaluate("events.hover(true)")
        page.evaluate("events.hover(false)")
        page.wait_for_timeout(400)
        expect(page.locator("#notch.welcome")).to_be_visible()
        assert page.evaluate("calls.map(c => c[0])").count("set_pinned") >= 1  # clickable
        assert not [c for c in page.evaluate("calls.map(c => c[0])") if c in TOUCHY], "acted before the answer"
        # Every line fits (no cut-off text).
        cut = page.evaluate("""[...document.querySelectorAll('.wl-title,.wl-text,.wl-small,.wl-undo')]
          .filter(e => e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 1).map(e => e.className)""")
        assert not cut, cut
        page.get_by_role("button", name=button, exact=True).click()
        expect(page.locator("#notch.welcome")).to_have_count(0)
        assert page.evaluate(ASKED) == [connect]
        assert not page.errors, page.errors
        page.close()

    # Settings → Reset keeps what was allowed (it must never say yes for you).
    page = browser.new_page()
    page.add_init_script("""
      window.calls = [];
      window.__TAURI__ = { event: { listen() {} }, core: { async invoke(cmd, args) {
        calls.push([cmd, args]);
        if (cmd === "get_settings") return { theme: "sorbet", companion: "pip", notch_tools: [], hidden_tabs: [], shortcuts: {},
          agents_asked: true, agent_hooks_off: ["codex"], limits_ok: false };
        return null; } } };
      window.confirm = () => true;""")
    page.goto(base + "settings.html")
    page.locator("#reset").evaluate("(b) => b.click()")
    page.wait_for_timeout(700)
    saved = page.evaluate("calls.filter(c => c[0] === 'set_settings').at(-1)?.[1].settings")
    assert saved and saved["agents_asked"] and saved["agent_hooks_off"] == ["codex"] and saved["limits_ok"] is False, saved
    browser.close()
print("welcome: ok")
