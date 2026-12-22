"""Drag / click the song bar to jump (main.js "Drag (or click) the song bar").

Part 1: mocked Tauri (records invoke calls): Media tab + Home bar, can_seek on/off.
Part 2: the browser preview ?demo=expanded in all 3 themes, mid-drag screenshots.
Run: python tests/seek.py   (screenshots go to $NOTCHY_SHOTS, default /tmp)
"""
import os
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
shots = Path(os.environ.get("NOTCHY_SHOTS", "/tmp"))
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
  window.song = { track_id:"1", title:"Seek me", artist:"Test", app:"Spotify.exe",
    duration_ms:200000, position_ms:20000, playing:false, updated_at_ms:Date.now(), can_seek:true };
"""


def bar_point(page, sel, frac, dy=0):
    box = page.locator(sel).bounding_box()
    return box["x"] + box["width"] * frac, box["y"] + box["height"] / 2 + dy


def seeks(js):
    return js("calls.filter(c => c[0] === 'media_seek').map(c => c[1].positionMs)")


with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")
    page = browser.new_page(viewport={"width": 560, "height": 300})
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_default_timeout(3000)
    page.add_init_script(MOCK)
    page.goto(url)
    js, mouse = page.evaluate, page.mouse
    page.wait_for_function("!document.documentElement.classList.contains('intro')")

    # ---- Media tab ----
    js("events.media(song); state.tab = 'media'; events.hover(true)")
    page.wait_for_function("mode() === 'expanded'")
    expect(page.locator(".progress.can-seek")).to_have_count(1)
    page.wait_for_timeout(500)  # grow animation
    x, y = bar_point(page, ".progress", 0.25)
    mouse.move(x, y)
    mouse.down()
    # Dragging: pinned, time follows the pointer, no seek sent yet.
    x, y = bar_point(page, ".progress", 0.75, dy=25)  # pointer slid below the bar
    mouse.move(x, y, steps=5)
    page.wait_for_timeout(80)
    assert js("seek.drag !== null && lastPinned === true")
    assert page.locator(".pos").text_content() == "2:30", page.locator(".pos").text_content()
    assert seeks(js) == []
    # A 1 s update from Rust during the drag must not move the thumb back.
    js("events.media({...song, position_ms: 21000})")
    page.wait_for_timeout(80)
    assert page.locator(".pos").text_content() == "2:30"
    # Past the right end = the end.
    mouse.move(x + 400, y, steps=3)
    page.wait_for_timeout(50)
    assert page.locator(".pos").text_content() == "3:20"
    mouse.move(x, y, steps=3)
    mouse.up()
    page.wait_for_timeout(80)
    assert seeks(js) == [150000], seeks(js)
    assert page.locator(".pos").text_content() == "2:30"
    assert js("seek.drag === null")
    # A stale update with the OLD spot right after the jump is ignored...
    js("events.media({...song, position_ms: 21000})")
    page.wait_for_timeout(80)
    assert page.locator(".pos").text_content() == "2:30"
    # ...and the player's real new spot is taken.
    js("events.media({...song, position_ms: 151000})")
    page.wait_for_timeout(80)
    assert page.locator(".pos").text_content() == "2:31"
    # Plain click = jump to that spot.
    x, y = bar_point(page, ".progress", 0.5)
    mouse.click(x, y)
    page.wait_for_timeout(80)
    assert seeks(js)[-1] == 100000, seeks(js)
    assert page.locator(".pos").text_content() == "1:40"

    # ---- Player that can't seek: bar as before, click does nothing ----
    js("events.media({...song, track_id: '2', can_seek: false})")
    page.wait_for_timeout(80)
    expect(page.locator(".progress.can-seek")).to_have_count(0)
    assert js("getComputedStyle(document.querySelector('.progress')).cursor") != "pointer"
    n = len(seeks(js))
    x, y = bar_point(page, ".progress", 0.9)
    mouse.click(x, y)
    page.wait_for_timeout(80)
    assert len(seeks(js)) == n

    # ---- Home music card bar ----
    js("events.media({...song, track_id: '3'}); state.tab = 'home'; render()")
    page.wait_for_function("mode() === 'home'")
    page.wait_for_timeout(500)
    if page.locator(".wm-bar").is_visible():
        expect(page.locator(".wm-bar.can-seek")).to_have_count(1)
        x, y = bar_point(page, ".wm-bar", 0.1)
        mouse.move(x, y)
        mouse.down()
        x, y = bar_point(page, ".wm-bar", 0.6)
        mouse.move(x, y, steps=4)
        page.wait_for_timeout(60)
        expect(page.locator(".wm-bar .seek-tip")).to_be_visible()
        assert page.locator(".wm-bar .seek-tip").text_content() == "2:00"
        page.screenshot(path=str(shots / "seek-home.png"))
        mouse.up()
        page.wait_for_timeout(60)
        assert seeks(js)[-1] == 120000, seeks(js)
        expect(page.locator(".wm-bar .seek-tip")).to_be_hidden()
    else:
        print("note: Home music card not on screen in this layout; skipped")
    # ---- Play/pause: the button changes at once, whatever the player does ----
    js('''() => {
      window.toggles = []; window.real = {...song, track_id: '4', playing: true, updated_at_ms: Date.now()};
      const old = __TAURI__.core.invoke;
      __TAURI__.core.invoke = (cmd, args) =>
        cmd === 'media_control' ? new Promise((ok, no) => toggles.push({ok, no}))
        : cmd === 'get_media' ? Promise.resolve(real) : old(cmd, args);
      state.tab = 'media'; events.media(real);
    }''')
    playing = lambda: js("state.media.playing")
    if js("(async () => { invoke('media_control', {}); return toggles.length })()") == 1:
        js("toggles.shift().ok()")
    else:
        raise AssertionError("mock not used by invoke()")
    page.wait_for_function("mode() === 'expanded'")
    page.wait_for_timeout(300)
    click = lambda: js("document.querySelector('.controls .play').click()")
    click()
    assert playing() is False, "pause must show before the player answers"
    js("events.media({...real})")  # late news from before the click
    assert playing() is False
    page.wait_for_timeout(50)
    js("toggles.shift().ok()")
    page.wait_for_timeout(50)
    js("real = {...real, playing: false}; events.media(real)")
    assert playing() is False and js("playHold === null")
    # Quick double click: both count, one after the other, and it ends where it began.
    click(); click()
    page.wait_for_timeout(50)
    assert playing() is False and js("toggles.length") == 1
    js("toggles.shift().ok()")
    page.wait_for_timeout(50)
    js("events.media({...real, playing: true})")  # the in-between state must not flash
    assert playing() is False and js("toggles.length") == 1
    js("toggles.shift().ok()")
    page.wait_for_timeout(50)
    js("events.media({...real})")
    assert js("playHold === null")
    # The player refuses: the button goes back to the truth by itself.
    click()
    page.wait_for_timeout(50)
    assert playing() is True
    js("toggles.shift().no('x')")
    page.wait_for_timeout(1700)
    assert playing() is False and js("playHold === null")

    assert not errors, errors
    page.close()

    # ---- Browser preview, 3 themes ----
    for theme in ("sorbet", "frost", "champagne"):
        page = browser.new_page(viewport={"width": 560, "height": 260}, device_scale_factor=2)
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.goto(f"{url}?demo=expanded&theme={theme}")
        page.wait_for_timeout(900)
        expect(page.locator(".progress.can-seek")).to_have_count(1)
        x, y = bar_point(page, ".progress", 0.3)
        page.mouse.move(x, y)
        page.mouse.down()
        x, y = bar_point(page, ".progress", 0.7)
        page.mouse.move(x, y, steps=4)
        page.wait_for_timeout(80)
        shown = page.locator(".pos").text_content()
        assert shown in ("2:29", "2:30"), (theme, shown)  # 0.7 × 3:34 = 2:29.8
        page.screenshot(path=str(shots / f"seek-{theme}.png"))
        page.mouse.up()
        page.wait_for_timeout(300)
        assert page.locator(".pos").text_content() in ("2:29", "2:30")
        page.close()

    assert not errors, errors
    browser.close()
    print("seek: all checks passed")
