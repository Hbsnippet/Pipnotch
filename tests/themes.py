"""Theme checks. Run with: python tests/themes.py (needs Playwright + `chromium` on PATH).

- every theme in src/themes/index.js sets every token in src/themes/tokens.js
- Sorbet also sets its card tokens, its fonts load from the app (no CDN), cards use dark ink
- a saved theme that no longer exists (e.g. the removed "ember") falls back to sorbet (the default)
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
base = f"http://127.0.0.1:{server.server_port}"

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")
    page = browser.new_page(viewport={"width": 900, "height": 420})
    errors, outside = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: r.url.startswith(base) or r.url.startswith("data:") or outside.append(r.url))

    page.goto(f"{base}/index.html?demo=home")
    page.add_script_tag(url=f"{base}/themes/tokens.js")
    themes = page.evaluate("THEME_IDS")
    assert themes == ["frost", "champagne", "sorbet"], themes
    for theme in themes:
        missing = page.evaluate("""(t) => {
          document.documentElement.dataset.theme = t;
          const cs = getComputedStyle(document.documentElement);
          const need = THEME_TOKENS.concat(t === "sorbet" ? SORBET_TOKENS : []);
          return need.filter((n) => !cs.getPropertyValue(n).trim());
        }""", theme)
        assert not missing, f"{theme} is missing {missing}"

    assert page.evaluate('themeId("ember")') == "sorbet"

    page.goto(f"{base}/index.html?demo=home&theme=sorbet")
    page.wait_for_timeout(500)
    ink = page.evaluate("getComputedStyle(document.querySelector('.w-stats')).color")
    assert ink == "rgb(27, 28, 30)", ink  # dark ink on pastel, never white
    page.goto(f"{base}/index.html?demo=timer&theme=sorbet")
    page.wait_for_timeout(500)
    assert page.evaluate("document.fonts.check('40px Doto') && [...document.fonts].some(f => f.family.includes('Doto') && f.status === 'loaded')")
    assert "Doto" in page.evaluate("getComputedStyle(document.querySelector('.tm-display')).fontFamily")

    # Companions: 13, unknown/old ids become Pip, the resting pill shows one, picker saves a pick.
    page.goto(f"{base}/index.html?demo=idle&theme=frost&companion=ghost")
    page.wait_for_timeout(300)
    assert page.evaluate("COMPANIONS.length") == 13
    assert page.evaluate("document.querySelector('.companion-wrap').dataset.id") == "pip"
    assert page.evaluate("getComputedStyle(document.querySelector('.c-body')).animationName").startswith("c-breathe")
    # Home widgets keep their accent colour (it was lost once: the variable's name was taken).
    assert page.evaluate("getComputedStyle(document.querySelector('.w')).getPropertyValue('--wc')")
    assert page.evaluate("getComputedStyle(document.querySelector('.w-stats, .w')).backgroundImage") != "none"
    page.goto(f"{base}/settings.html?theme=sorbet")
    page.get_by_text("Appearance", exact=True).first.click()
    page.click("#companions [data-id=octo]")
    assert page.evaluate("settings.companion") == "octo"
    assert page.evaluate("document.querySelector('#companions .on').dataset.id") == "octo"

    # The switch for its animation is there, on by default, and saves.
    row = page.locator("label.row", has=page.locator("[data-key=companion_motion]"))
    assert page.evaluate("document.querySelector('[data-key=companion_motion]').checked")
    row.click()
    assert page.evaluate("settings.companion_motion") is False

    assert not outside, f"requests left the app: {outside}"
    assert not errors, errors
    browser.close()
print("Theme and companion checks passed")
