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
    browser = playwright.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")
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
          if (command === "set_radio") { window.off = !args.enabled; return; }
          if (command === "cover_search") return "record.svg?matched";
          if (command === "connection") {
            if (window.off) return { enabled: false, label: "Off" };
            if (args.kind === "bluetooth") throw Error("Unavailable");
            return { enabled: true, label: "Wi-Fi <home> with a really long network name" };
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
    expect(find("[data-switch=bluetooth]")).to_be_disabled()
    switch = find("[data-switch=wifi]")
    expect(switch).to_have_attribute("aria-checked", "true")
    switch.click()
    expect(switch).to_have_attribute("aria-checked", "false")
    expect(find("[data-radio=wifi] small")).to_have_text("Off")
    switch.click()
    expect(switch).to_have_attribute("aria-checked", "true")
    page.evaluate("events.settings({...state.settings, radio_controls:false})")
    expect(switch).to_be_hidden()
    page.evaluate("events.settings({...state.settings, radio_controls:true})")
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
    page.evaluate("events.settings({...state.settings, show_recent:false, show_wifi:false, show_bluetooth:false})")
    expect(find(".recent")).to_be_hidden()
    assert page.evaluate("SIZES.home[1]") == 200
    page.evaluate("events.settings({...state.settings, show_recent:true, show_wifi:true, show_bluetooth:true})")
    page.evaluate("events.media({...track, art:'record.svg?real'})")
    expect(find(".wm-art")).to_have_attribute("src", "record.svg?real")
    page.evaluate("""window.blank = document.createElement('canvas');
        blank.width = blank.height = 64;
        events.media({...track, art:blank.toDataURL()})""")
    assert not page.evaluate("validCover(blank.toDataURL())")
    expect(find(".wm-art")).to_have_attribute("src", "record.svg?real")
    assert page.evaluate("!calls.some(([k]) => k === 'cover_search')")
    page.evaluate("events.settings({...state.settings, cover_search:true})")
    find("[data-hm-media=next]").click()
    page.evaluate("events.media({...track, track_id: '2', title: 'Second'})")
    expect(find(".wm-title")).to_have_text("Second")
    expect(find(".wm-lyric")).to_be_empty()
    expect(find(".wm-art")).to_have_attribute("src", "record.svg?matched", timeout=6500)
    page.evaluate("events.media({...track, track_id:'2', title:'Second', art:'record.svg?late'})")
    expect(find(".wm-art")).to_have_attribute("src", "record.svg?late")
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
    # A text box must not hold the notch open once the mouse is gone.
    typing = "state.typing"
    page.evaluate("events.hover(true); state.tab = 'timer'; render()")
    page.wait_for_function("mode() === 'timer'")
    find(".task-input").click()
    page.keyboard.type("Buy milk")
    page.keyboard.press("Enter")
    expect(find(".task-text").first).to_have_text("Buy milk")
    page.keyboard.type("and bread")  # the box is still ready for the next task
    page.keyboard.press("Enter")
    expect(find(".task-text").first).to_have_text("and bread")
    assert page.evaluate(typing)
    page.evaluate("window.leftAt = performance.now(); events.hover(false)")
    page.wait_for_function("SIZES[mode()][1] < 60")
    assert page.evaluate("performance.now() - leftAt") < 900
    assert page.evaluate("calls.filter(([k]) => k === 'set_typing').at(-1)[1].on") is False
    # Half-written: stays while you think, closes later, and the text is kept.
    page.evaluate("events.hover(true)")
    page.wait_for_function("mode() === 'timer'")
    find(".task-input").click()
    page.keyboard.type("Call Sam")
    page.evaluate("events.hover(false)")
    page.wait_for_timeout(3500)
    assert page.evaluate("mode()") == "timer"
    page.evaluate("typedAt -= 9000; letGoWhenAway(false)")
    page.wait_for_function("SIZES[mode()][1] < 60")
    assert find(".task-input").input_value() == "Call Sam"
    # Box clicked, nothing typed, mouse away: closes after 3 s. Mouse back in time: stays.
    page.evaluate("document.querySelector('.task-input').value = ''; events.hover(true)")
    page.wait_for_function("mode() === 'timer'")
    find(".task-input").click()
    page.evaluate("events.hover(false)")
    page.wait_for_timeout(1000)
    assert page.evaluate("mode()") == "timer"
    page.evaluate("events.hover(true)")
    page.wait_for_timeout(2600)
    assert page.evaluate("mode() === 'timer' && state.typing")
    page.evaluate("events.hover(false)")
    page.wait_for_function("SIZES[mode()][1] < 60", timeout=4000)
    assert not errors, errors
    browser.close()
server.shutdown()
print("Home and Media checks passed")
