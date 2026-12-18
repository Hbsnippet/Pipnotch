"""Run with python tests/home.py after installing Playwright and Chromium."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from shutil import which
from threading import Thread

from playwright.sync_api import sync_playwright, expect


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


root = Path(__file__).resolve().parents[1] / "src"
server = ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=root))
Thread(target=server.serve_forever, daemon=True).start()

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=which("chromium"))
    page = browser.new_page(viewport={"width": 560, "height": 260})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.add_init_script("""
      window.calls = [];
      window.events = {};
      window.track = { track_id: "1", title: "First", artist: "Artist",
        playing: true, position_ms: 500, duration_ms: 64000, updated_at_ms: Date.now() };
      window.__TAURI__ = {
        event: { listen(name, callback) { events[name] = payload => callback({ payload }); } },
        core: { async invoke(command, args) {
          calls.push([command, args]);
          if (command === "get_media") return track;
          if (command === "lyrics_get" && args.title === "First") return { synced: "[00:00]First lyric" };
          if (command === "recent_apps") return window.empty ? [] : [{ pid: 21, name: "Code" }];
          if (command === "connection") {
            if (args.kind === "bluetooth") throw Error("Unavailable");
            return { active: true, label: "Wi-Fi <home> with a really long network name" };
          }
          if (command === "media_control" && args.action === "toggle") throw Error("Blocked");
          return null;
        } }
      };
    """)
    page.goto(f"http://127.0.0.1:{server.server_port}/index.html")
    page.evaluate("events.hover(true)")
    find = page.locator
    expect(find(".wm-lyric")).to_have_text("First lyric")
    expect(find("[data-radio=wifi] small")).to_contain_text("<home>")
    expect(find("[data-radio=bluetooth] small")).to_have_text("Unavailable")
    find("[data-radio=wifi]").click()
    find("[data-radio=bluetooth]").click()
    find(".app-list button").click()
    assert page.evaluate("calls.filter(([k]) => ['connection_settings','switch_app'].includes(k))") == [
        ["connection_settings", {"kind": "wifi"}],
        ["connection_settings", {"kind": "bluetooth"}],
        ["switch_app", {"pid": 21}],
    ]
    page.evaluate("window.empty = true; refreshShortcuts()")
    expect(find(".app-list")).to_have_text("No open apps")
    find("[data-hm-media=next]").click()
    page.evaluate("events.media({...track, track_id: '2', title: 'Second'})")
    expect(find(".wm-title")).to_have_text("Second")
    expect(find(".wm-lyric")).to_be_empty()
    find("[data-tab=media]").click()
    expect(find(".title")).to_have_text("Second")
    find("[data-media=toggle]").click()
    expect(find(".action-note")).to_contain_text("Playback unavailable")
    assert page.evaluate("state.media.playing")
    find("[data-media=next]").click()
    expect(find(".action-note")).to_contain_text("Track unchanged", timeout=5000)
    assert page.evaluate("calls.filter(([k]) => k === 'media_control').map(([,a]) => a.action)") == [
        "next", "toggle", "next"
    ]
    assert not errors, errors
    browser.close()
server.shutdown()
print("Home and Media checks passed")
