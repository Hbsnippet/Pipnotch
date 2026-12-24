"""Check the resting and music states in Chromium with simulated Windows events."""
import re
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
    page.set_default_timeout(3000)
    page.add_init_script("""
      window.calls = [];
      window.events = {};
      window.__TAURI__ = {
        event: { listen(name, cb) { events[name] = payload => cb({payload}); } },
        core: { async invoke(cmd, args) {
          calls.push([cmd, args]);
          if (cmd === "lyrics_get" && args.title === "First") return {
            synced: "[00:00]One little light\\n[00:03]A long line to fit in a tiny space without missing any words\\n[00:10]Last line\\n[00:13]"
          };
          return null;
        } }
      };
      window.song = { track_id:"1", title:"First", artist:"Test", duration_ms:20000,
        position_ms:1000, playing:true, updated_at_ms:0 };
    """)
    page.goto(f"http://127.0.0.1:{server.server_port}/index.html")
    js = page.evaluate
    find = page.locator
    current = find(".phrase span:not(.leaving)")
    expect(find(".companion-wrap")).to_be_visible()
    expect(find(".compact-time")).not_to_be_empty()
    assert js("mode() === 'line' && SIZES.line[0] === 110")
    # Design pack 04: one of 13 SVG companions, CSS motion only (breathe/blink/glance),
    # no orbit and no rotation, and the clock never moves.
    assert js("document.querySelector('.companion-wrap').dataset.id") == "pip"
    assert js("getComputedStyle(document.querySelector('.companion .c-body')).animationName").startswith("c-breathe")
    assert js("getComputedStyle(document.querySelector('.companion .c-eyes')).animationName") in ("c-blink, c-look", "c-blink2, c-look2")
    no_turn = js("""() => [...document.styleSheets].flatMap((s) => [...s.cssRules])
      .filter((r) => r.type === CSSRule.KEYFRAMES_RULE && r.name.startsWith('c-'))
      .every((r) => !/rotate/.test(r.cssText))""")
    assert no_turn
    # Idle CPU: nothing may animate at 60 fps for ever. The companion plays short moments made
    # of small steps, then sits still; the frame loop stops when no music is on screen.
    smooth = '''() => document.getAnimations().filter((a) => a.playState === "running" && a.animationName
      && a.effect.getTiming().iterations === Infinity
      && a.effect.getKeyframes().some((k) => !k.easing.startsWith("steps"))).map((a) => a.animationName)'''
    assert js("document.querySelector('.companion-wrap').classList.contains('moving')")
    assert js(smooth) == []
    page.wait_for_function("!progressLoop")
    # Settings → "Companion animation" off: it sits still, also while an agent works. On: moves again.
    moving = "document.querySelector('.companion-wrap').getAnimations({subtree: true}).length"
    assert js(moving) > 0
    js("events.settings({...state.settings, companion_motion: false}); companion.setWorking(true)")
    assert js(moving) == 0
    js("events.settings({...state.settings, companion_motion: true})")
    assert js(moving) > 0
    assert js(smooth) == []
    js("companion.setWorking(false)")
    # Less memory at rest: Rust is told when the notch rests, and at once when it opens.
    js("setResting(true); events.hover(true)")
    page.wait_for_function("calls.some(([c, a]) => c === 'set_resting' && a.on === false)")
    js("events.hover(false)")
    page.wait_for_function("mode() === 'line'")
    # Measure the resting clock once the startup fade has finished.
    page.wait_for_function("!document.documentElement.classList.contains('intro')")
    clock_x = js("document.querySelector('.compact-time').getBoundingClientRect().x")
    page.wait_for_timeout(600)
    assert js("document.querySelector('.compact-time').getBoundingClientRect().x") == clock_x
    js("events.settings({...state.settings, auto_hide:false})")
    assert js("mode() === 'idle'")
    js("events.media(song)")
    expect(current).to_have_text("One little light")
    expect(find(".mini-art")).to_be_visible()
    expect(find(".bars")).to_be_visible()
    assert js("calls.filter(([c])=>c==='set_hit_rect').at(-1)[1].rect.w") == 252

    # The same phrase boundaries should follow the clock in either direction.
    js("events.media({...song,position_ms:3100})")
    expect(current).to_contain_text("A long")
    assert js("phrases.join(' ') === lyr.lines[1].text")
    js("events.media({...song,position_ms:9500})")
    expect(current).to_contain_text("words")
    js("events.media({...song,position_ms:11000})")
    expect(current).to_have_text("Last line")
    js("events.media({...song,position_ms:14500})")
    expect(current).to_have_text("First")
    js("events.media(song)")
    expect(current).to_have_text("One little light")
    js("events.settings({...state.settings,lyrics:false})")
    expect(current).to_have_text("First")
    expect(find(".wm-lyric")).to_be_empty()
    js("events.settings({...state.settings,lyrics:true})")
    expect(current).to_have_text("One little light")

    js("events.media({...song,position_ms:15000});events.hover(true)")
    expect(find(".wm-bar.timed")).to_be_visible()
    for selector in [".wm-bar", ".progress"]:
        if selector == ".progress":
            find('[data-tab=media]').click()
        track = find(selector)
        expect(track).to_have_class(re.compile("timed"))
        assert track.evaluate("el => el.style.getPropertyValue('--played')") == "75%"
        crest = track.locator("path").first
        js("events.level(.75)")
        page.wait_for_timeout(150)
        before = crest.get_attribute("d")
        page.wait_for_timeout(140)
        assert before and before != crest.get_attribute("d")
        js("events.media({...song, playing:false, position_ms:15000})")
        expect(crest).to_have_attribute("d", "")
        js("events.media({...song,position_ms:15000})")
    js("events.media({...song, duration_ms:0})")
    expect(find(".pos")).to_have_text("–:––")
    expect(find(".progress.timed")).to_have_count(0)
    find('[data-tab=home]').click()
    expect(find(".wm-bar.timed")).to_have_count(0)
    js("events.media({...song, track_id:'2',title:'No lyrics'});events.hover(false)")
    expect(current).to_have_text("No lyrics")
    # The small music pill: fewer level updates asked, and no endless 60 fps animation.
    assert js("calls.filter(([c]) => c === 'set_level_watch').at(-1)[1]") == {"on": True, "pill": True}
    js("events.level(.5)")
    page.wait_for_function("notch.classList.contains('live-level')")
    assert [a for a in js(smooth) if a != "marquee"] == []
    js("events.media({...song,playing:false})")
    expect(find(".companion-wrap")).to_be_visible()
    assert not errors, errors
    browser.close()
server.shutdown()
print("Companion, compact lyrics and both progress waves passed")
