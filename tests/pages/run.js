// BrowserCraft - tests of the interface pages and page scripts in scripts/
// (the bar, menus, Settings, site permissions, tab search, Reader mode,
// translator, forms, Web only on Google, Flash),
// in Chromium with Playwright. Run:  npm install playwright && npx playwright install chromium
//                                     node tests/pages/run.js
// Exits with code 1 when a check fails.
const { chromium } = require('playwright');
const assert = require('assert');
const fs = require('fs');
const path = require('path');

const S = path.join(__dirname, '..', '..', 'scripts') + path.sep;
const read = (f) => fs.readFileSync(S + f, 'utf8');
// window.chrome.webview as BrowserCraft's pages get it; messages to the page go through __send.
const BRIDGE = `window.__posted=[];window.chrome={webview:{postMessage:(m)=>window.__posted.push(m),addEventListener:(t,f)=>{window.__wvl=f}}};window.__send=(d)=>window.__wvl&&window.__wvl({data:d});`;

let failed = 0;
async function test(name, fn) {
  try {
    await fn();
    console.log('ok   ' + name);
  } catch (e) {
    failed++;
    console.log('FAIL ' + name + '\n     ' + (e && e.stack || e).toString().split('\n').slice(0, 4).join('\n     '));
  }
}

(async () => {
  const browser = await chromium.launch();
  const page = async (opts = {}) => {
    const p = await browser.newPage({ viewport: { width: opts.w || 1100, height: opts.h || 800 } });
    p.errors = [];
    p.on('pageerror', (e) => p.errors.push(e.message));
    return p;
  };
  // Suppa's own pages, served from scripts/ like BrowserCraft does.
  const own = async (file, opts) => {
    const p = await page(opts);
    await p.route('https://browsercraft.ui/**', (r) => r.fulfill({ path: S + r.request().url().split('/').pop().split('?')[0] }));
    await p.addInitScript(BRIDGE);
    await p.goto('https://browsercraft.ui/' + file);
    return p;
  };

  await test('bar: nothing animates while no tab plays (idle CPU), a playing tab does', async () => {
    const p = await own('ui.html', { w: 1100, h: 120 });
    await p.waitForTimeout(150);
    const tabs = (a) => [{ id: 1, t: 'One', u: 'https://a.test/', s: 'done' }, { id: 2, t: 'Two', u: 'https://b.test/', s: 'done', a }];
    await p.evaluate((t) => __send({ type: 'sync', tabs: t, active: 0, url: 'https://a.test/' }), tabs(false));
    await p.waitForTimeout(300);
    assert.equal(await p.evaluate(() => document.getAnimations().filter((a) => a.playState === 'running' && a.effect.getTiming().iterations === Infinity).length), 0);
    await p.evaluate((t) => __send({ type: 'sync', tabs: t, active: 0, url: 'https://a.test/' }), tabs(true));
    await p.waitForTimeout(300);
    assert.ok(await p.evaluate(() => document.getAnimations().some((a) => a.animationName === 'suppa-eq')));
  });

  await test('bar: pixel shift moves text and icons, not the boxes; tab styles and animations off', async () => {
    const p = await own('ui.html', { w: 1100, h: 120 });
    await p.waitForTimeout(150);
    await p.evaluate(() => __send({ type: 'sync', tabs: [{ id: 1, t: 'One', u: 'https://a.test/', s: 'done' }, { id: 2, t: 'Two', u: 'https://b.test/', s: 'done' }], active: 0, url: 'https://a.test/' }));
    await p.evaluate(() => __send({ type: 'init', dark: true, colors: {}, shift: [0, 0], tab_style: 'outline', animations: false, effects: true }));
    await p.waitForTimeout(100);
    const box = () => p.evaluate(() => { const r = document.querySelector('.tab').getBoundingClientRect(); return [r.x, r.y]; });
    const title = () => p.evaluate(() => { const r = document.querySelector('.tab .title').getBoundingClientRect(); return [r.x, r.y]; });
    const icon = () => p.evaluate(() => { const r = document.querySelector('#back svg').getBoundingClientRect(); return [r.x, r.y]; });
    const [b0, t0, i0] = [await box(), await title(), await icon()];
    await p.evaluate(() => __send({ type: 'shift', x: 2, y: -1 }));
    await p.waitForTimeout(50);
    const [b1, t1, i1] = [await box(), await title(), await icon()];
    assert.deepEqual(b1, b0, 'the tab itself stays');
    assert.deepEqual([t1[0] - t0[0], t1[1] - t0[1]], [2, -1], 'its name moves');
    assert.deepEqual([i1[0] - i0[0], i1[1] - i0[1]], [2, -1], 'icons move');
    const cls = await p.evaluate(() => document.body.className);
    assert.ok(/tabs-outline/.test(cls) && /no-anim/.test(cls) && /\bfx\b/.test(cls), cls);
    // Outline: the selected tab has no filled background.
    assert.equal(await p.evaluate(() => getComputedStyle(document.querySelector('.tab.active')).backgroundColor), 'rgba(0, 0, 0, 0)');
    // Animations off: tabs don't slide.
    assert.equal(await p.evaluate(() => getComputedStyle(document.querySelector('.tab')).transitionDuration.split(',').every((d) => parseFloat(d) === 0)), true);
    await p.evaluate(() => __send({ type: 'init', dark: true, colors: {}, shift: [0, 0], tab_style: 'underline', animations: true, effects: false }));
    await p.waitForTimeout(50);
    assert.deepEqual(await title(), t0, 'back at its place');
    const cls2 = await p.evaluate(() => document.body.className);
    assert.ok(/tabs-underline/.test(cls2) && !/tabs-outline|no-anim|\bfx\b/.test(cls2), cls2);
    // Tab width: two tabs have room, so both get the chosen width.
    await p.evaluate(() => __send({ type: 'init', dark: true, colors: {}, tab_width: 300, animations: false }));
    await p.waitForTimeout(50);
    assert.equal(await p.evaluate(() => Math.round(document.querySelector('.tab:not(.active)').getBoundingClientRect().width)), 300);
    assert.deepEqual(p.errors, []);
  });

  await test('bar: when tabs are squeezed, the selected one keeps room for its name', async () => {
    const p = await own('ui.html', { w: 1000, h: 120 });
    await p.waitForTimeout(150);
    const tabs = Array.from({ length: 8 }, (_, i) => ({ id: i + 1, t: 'Page number ' + (i + 1), u: 'https://a' + i + '.test/', s: 'done' }));
    await p.evaluate((t) => __send({ type: 'sync', tabs: t, active: 4, url: 'https://a4.test/' }), tabs);
    await p.waitForTimeout(400);
    const w = await p.evaluate(() => [...document.querySelectorAll('.tab')].map((e) => parseFloat(e.style.width)));
    assert.ok(w[4] >= 150 && w[4] > w[0] + 40, JSON.stringify(w));
    assert.ok(w.every((x, i) => i === 4 || x >= 48));
    assert.deepEqual(p.errors, []);
  });

  await test('menu: items with icons, row buttons send their id', async () => {
    const p = await own('menu.html', { w: 380, h: 600 });
    await p.evaluate(() => __send({ type: 'show', dark: true, accent: '#5b9dff', radius: 10, colors: {}, items: [
      { id: 1, l: 'New tab', g: 'newtab', sub: [], ctx: [] },
      { id: 2, l: 'video.mp4', sub: [], ctx: [], b: [{ id: 7, g: 'stop', t: 'Stop' }] },
    ] }));
    await p.waitForTimeout(200);
    assert.equal(await p.locator('.it .gi').count(), 1);
    await p.click('.rb');
    const acts = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'act');
    assert.deepEqual(acts[0].data, { btn: 7 });
    assert.deepEqual(p.errors, []);
  });

  await test('menu: address bar suggestions (as wide as the bar, arrow-key row, pick)', async () => {
    const p = await own('menu.html', { w: 900, h: 300 });
    const row = (id, l, g, k, x) => ({ id, l, g, k: k || '', i: '', c: false, e: true, s: false, h: false, H: false, P: false, d: false, b: [], sub: [], ctx: [], x: x || null });
    await p.evaluate((items) => __send({ type: 'show', dark: true, accent: '#5b9dff', on_accent: '#fff', radius: 10, colors: {}, items }), [
      row(1, 'rust', 'search', '', { minw: 700, suggest: true, sel: -1 }),
      row(2, 'The Rust book', 'history', 'doc.rust-lang.org'),
      row(3, 'Rust playground', 'grid', 'Switch to tab'),
    ]);
    await p.waitForTimeout(150);
    assert.equal(Math.round((await p.locator('#m').boundingBox()).width), 700);
    assert.equal(await p.locator('#m.suggest .it').count(), 3);
    await p.evaluate(() => __send({ type: 'select_row', i: 2 }));
    assert.equal(await p.locator('.it.sel .lab').textContent(), 'Rust playground');
    await p.click('.it >> nth=1');
    const picks = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'pick');
    assert.deepEqual(picks, [{ cmd: 'pick', id: 2 }]);
    assert.deepEqual(p.errors, []);
  });

  await test('menu: player card (live stream has no seek bar)', async () => {
    const p = await own('menu.html', { w: 640, h: 500 });
    await p.evaluate(() => __send({ type: 'show', dark: true, accent: '#5b9dff', radius: 10, colors: {}, items: [
      { id: 0, l: '', sub: [], ctx: [], x: { kind: 'player', tab: 3, title: 'Live', playing: true, pos: 5, dur: 0, live: true, video: true, vol: 70 } },
      { id: 0, l: '', sub: [], ctx: [], x: { kind: 'player', tab: 4, title: 'Song', playing: false, pos: 10, dur: 200, video: false, vol: 100 } },
    ] }));
    await p.waitForTimeout(200);
    assert.equal(await p.locator('.card[data-tab="3"] .prog').count(), 0);
    assert.equal(await p.locator('.card[data-tab="4"] .prog').count(), 1);
    assert.deepEqual(p.errors, []);
  });

  await test('settings: OLED theme, tab style, screen care (pixel shift options dim while off)', async () => {
    const p = await own('settings.html');
    await p.evaluate(() => __send({ type: 'settings', platform: 'windows', lang: 'en', home: 'x', search: 0, engines: ['Google'], dark: true, accent: '#0078d4', windows_accent: '#0078d4', radius: 10, ui_scale: 100, on_accent: 'auto', tabs_pos: 'top', nav_pos: 'top', saved_pos: 'top', row_order: ['tabs', 'nav', 'saved'], theme: 'oled', tint: '#ff0000', tint_amount: 0, tab_corners: 'auto', corner_shape: 'round', icon_pack: 'line', colors: {}, palette: {}, adblock: true, cookies: true, cookie_mode: 'necessary', passwords: true, autofill: true, saved_bar: true, restore: true, auto_update: true, sleep: 5, discard: 30, allow: [], extensions: [], version: '0.0.0', engine: '1', scripts: 'x', data: 'y', fill_forms: true, offer_save: true, sync_on: false, dl_button: true, player_button: true, fonts: ['Arial'], ui_font: '', text_size: 100, show_donate: true, notifications: true, http_warning: true, google_web_only: false, flash: true, pixel_shift: false, shift_interval: 120, shift_px: 3, shift_pages: true, tab_style: 'filled', animations: true, effects: true }));
    await p.waitForTimeout(200);
    await p.evaluate(() => { location.hash = '#appearance'; });
    await p.waitForTimeout(100);
    assert.ok(await p.locator('#theme button[data-v="oled"].primary').count() === 1, 'OLED shown as chosen');
    assert.ok(await p.locator('#tab_style button[data-v="filled"].primary').count() === 1);
    assert.equal(await p.evaluate(() => document.querySelectorAll('.shift-opt.off').length), 3, 'options dim while pixel shift is off');
    assert.equal(await p.evaluate(() => document.getElementById('shift_px-val').textContent), '3 px');
    await p.click('#tab_style button[data-v="outline"]');
    await p.click('label.sw:has(#pixel_shift)');
    const sets = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'set');
    assert.ok(sets.some((m) => m.key === 'tab_style' && m.value === 'outline'), JSON.stringify(sets));
    assert.ok(sets.some((m) => m.key === 'pixel_shift' && m.value === true), JSON.stringify(sets));
    assert.deepEqual(p.errors, []);
  });

  await test('settings: renders, switches post their setting', async () => {
    const p = await own('settings.html');
    await p.evaluate(() => __send({ type: 'settings', platform: 'windows', lang: 'en', home: 'x', search: 0, engines: ['Google'], dark: true, accent: '#0078d4', windows_accent: '#0078d4', radius: 10, ui_scale: 100, on_accent: 'auto', tabs_pos: 'top', nav_pos: 'top', saved_pos: 'top', row_order: ['tabs', 'nav', 'saved'], theme: 'dark', tint: '#ff0000', tint_amount: 0, tab_corners: 'auto', corner_shape: 'round', icon_pack: 'line', colors: {}, palette: {}, adblock: true, cookies: true, cookie_mode: 'necessary', passwords: true, autofill: true, saved_bar: true, restore: true, auto_update: true, sleep: 5, discard: 30, allow: [], extensions: [], version: '0.0.0', engine: '1', scripts: 'x', data: 'y', fill_forms: true, offer_save: true, sync_on: false, dl_button: true, player_button: true, fonts: ['Arial'], ui_font: '', text_size: 100, show_donate: true, notifications: true, http_warning: true, google_web_only: false, flash: true }));
    await p.waitForTimeout(200);
    await p.evaluate(() => { location.hash = '#start'; });
    await p.waitForTimeout(100);
    await p.click('label.sw:has(#google_web_only)');
    const sets = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'set');
    assert.ok(sets.some((m) => m.key === 'google_web_only' && m.value === true), JSON.stringify(sets));
    assert.equal(await p.locator('#gen-row').isVisible(), false);
    assert.deepEqual(p.errors, []);
  });

  await test('translator: translates in place, again = original, new text too', async () => {
    const p = await page();
    await p.route('https://site.test/**', (r) => r.fulfill({ contentType: 'text/html', headers: { 'content-security-policy': "default-src 'self'; require-trusted-types-for 'script'" }, body: '<title>Releases page</title><h1>Releases</h1><p>Hello <b>world</b></p><input placeholder="Search here"><code>let x = 1</code><div id="d"></div>' }));
    await p.addInitScript(() => { window.__sent = []; window.chrome = { webview: { postMessage: (m) => window.__sent.push(m) } }; });
    await p.goto('https://site.test/');
    const core = fs.readFileSync(path.join(__dirname, '..', '..', 'src', 'translate_core.rs'), 'utf8');
    const js = core.slice(core.indexOf('r#"(function (tl)') + 3, core.indexOf("})('__TL__')\"#") + "})('__TL__')".length).replace('__TL__', 'ru');
    const reply = async () => {
      const sent = await p.evaluate(() => window.__sent.splice(0));
      for (const m of sent) {
        const v = JSON.parse(m.slice('suppa-translate:'.length));
        await p.evaluate(([id, list]) => window.__suppaTr.apply(id, list), [v.b, v.t.map((t) => '[' + t + ']')]);
      }
      return sent.length;
    };
    await p.evaluate(js);
    await reply();
    assert.equal(await p.textContent('h1'), '[Releases]');
    assert.equal(await p.getAttribute('input', 'placeholder'), '[Search here]');
    assert.equal(await p.textContent('code'), 'let x = 1');
    await p.evaluate(() => { document.getElementById('d').textContent = 'Loaded later'; });
    await p.waitForTimeout(600);
    await reply();
    assert.equal(await p.textContent('#d'), '[Loaded later]');
    await p.evaluate(js);
    assert.equal(await p.textContent('h1'), 'Releases');
    assert.deepEqual(p.errors, []);
  });

  await test('forms: sign-in password is sent only when BrowserCraft asks (Linux)', async () => {
    for (const ask of [false, true]) {
      const p = await page();
      await p.route('https://shop.test/**', (r) => r.fulfill({ contentType: 'text/html', body: '<form id="f" onsubmit="return false"><input name="username" id="u" autocomplete="username"><input type="password" id="p" autocomplete="current-password"><button>Sign in</button></form>' }));
      await p.addInitScript(`window.__sent=[];window.chrome={webview:{postMessage:(m)=>window.__sent.push(m)}};window.__bcLoginPw=${ask};`);
      await p.addInitScript({ content: read('forms.js') });
      await p.goto('https://shop.test/login');
      await p.fill('#u', 'ann');
      await p.fill('#p', 'pw-123');
      await p.evaluate(() => document.getElementById('f').requestSubmit());
      const m = (await p.evaluate(() => window.__sent)).find((x) => x.startsWith('suppa-login-submit:'));
      const v = JSON.parse(m.slice('suppa-login-submit:'.length));
      assert.equal(v.user, 'ann');
      assert.equal(v.password, ask ? 'pw-123' : undefined);
      assert.deepEqual(p.errors, []);
    }
  });

  await test('forms: key button works on a page with Trusted Types (Google sign-in)', async () => {
    const p = await page();
    await p.route('https://tt.test/**', (r) => r.fulfill({ contentType: 'text/html', headers: { 'Content-Security-Policy': "require-trusted-types-for 'script'" },
      body: '<form><input name="username" id="u" autocomplete="username"><input type="password" id="p" autocomplete="current-password"></form>' }));
    await p.addInitScript(`window.__sent=[];window.chrome={webview:{postMessage:(m)=>window.__sent.push(m)}};`);
    await p.addInitScript({ content: read('forms.js') });
    await p.goto('https://tt.test/login');
    await p.click('#p');
    await p.waitForTimeout(400);
    assert.equal(await p.evaluate(() => !!document.querySelector('suppa-fill')), true);
    assert.deepEqual(p.errors, []);
  });

  await test('settings: sync in Dropbox or Google Drive (shown choice, sends where), Other folder asks', async () => {
    const p = await own('settings.html');
    await p.evaluate(() => __send({ type: 'settings', platform: 'windows', lang: 'en', home: 'x', search: 0, engines: ['Google'], dark: true, accent: '#0078d4', windows_accent: '#0078d4', radius: 10, ui_scale: 100, on_accent: 'auto', tabs_pos: 'top', nav_pos: 'top', saved_pos: 'top', row_order: ['tabs', 'nav', 'saved'], theme: 'dark', tint: '#ff0000', tint_amount: 0, tab_corners: 'auto', corner_shape: 'round', icon_pack: 'line', colors: {}, palette: {}, adblock: true, cookies: true, cookie_mode: 'necessary', passwords: true, autofill: true, saved_bar: true, restore: true, auto_update: true, sleep: 5, discard: 30, allow: [], extensions: [], version: '0.0.0', engine: '1', scripts: 'x', data: 'y', fill_forms: true, offer_save: true, sync_on: true, dl_button: true, player_button: true, fonts: ['Arial'], ui_font: '', text_size: 100, show_donate: true, notifications: true, http_warning: true, google_web_only: false, flash: true }));
    await p.evaluate(() => { location.hash = '#passwords'; });
    await p.evaluate(() => __send({ type: 'wallet', logins: [], addresses: [], cards: [], paypal: [], sync: { on: true, place: 'gdrive', folder: 'G:\\My Drive\\BrowserCraft', gdrive: true, dropbox: false, has_pass: true, status: '', ok: true } }));
    await p.waitForTimeout(150);
    assert.equal(await p.locator('#sync-place button.primary').getAttribute('data-v'), 'gdrive');
    assert.equal(await p.locator('#sync-folder').textContent(), 'G:\\My Drive\\BrowserCraft');
    await p.click('#sync-place button[data-v="dropbox"]');
    await p.click('#sync-place button[data-v="custom"]');
    const posted = await p.evaluate(() => window.__posted);
    assert.ok(posted.some((m) => m.cmd === 'wallet' && m.op === 'sync_place' && m.value === 'dropbox'), JSON.stringify(posted));
    assert.ok(posted.some((m) => m.cmd === 'action' && m.name === 'sync_folder'));
    assert.ok(!posted.some((m) => m.op === 'sync_place' && m.value === 'custom'));
    // Not found on this PC: say so for the chosen app.
    await p.evaluate(() => __send({ type: 'wallet', logins: [], addresses: [], cards: [], paypal: [], sync: { on: true, place: 'gdrive', folder: '', gdrive: false } }));
    assert.ok((await p.locator('#sync-folder').textContent()).includes('No Google Drive found'));
    assert.deepEqual(p.errors, []);
  });

  await test('Web only: a button next to the search box (accent, hover text), stays next to a pinned search bar, look-alike hosts', async () => {
    const p = await page();
    await p.route('https://www.google.com/**', (r) => r.fulfill({ contentType: 'text/html', headers: { 'Content-Security-Policy': "require-trusted-types-for 'script'" }, body: '<form role="search" style="width:600px;height:46px"><textarea name="q"></textarea></form><div id="center_col"><div id="search">results</div></div>' }));
    await p.addInitScript(() => { window.__sent = []; window.chrome = { webview: { postMessage: (m) => window.__sent.push(m) } }; });
    await p.addInitScript({ content: read('webonly.js') });
    await p.goto('https://www.google.com/search?q=x');
    assert.ok((await p.evaluate(() => window.__sent)).includes('suppa-webonly-hello'));
    await p.evaluate(() => window.__bcWebOnly({ accent: '#ff9a3c', ink: '#1c1c1c', on: false }));
    assert.ok(p.url().endsWith('/search?q=x'));   // off: the search is left as it is
    // A round icon button right of the search box, in the accent colour, with a hover text.
    const box = await p.locator('form').boundingBox();
    const btn = await p.locator('#bc-webonly').boundingBox();
    assert.ok(btn.x >= box.x + box.width && btn.x < box.x + box.width + 60 && btn.width === 40, JSON.stringify([box, btn]));
    assert.equal(await p.evaluate(() => getComputedStyle(document.getElementById('bc-webonly')).color), 'rgb(255, 154, 60)');
    assert.ok((await p.getAttribute('#bc-webonly', 'href')).includes('udm=14'));
    await p.hover('#bc-webonly');
    assert.ok((await p.locator('#bc-webonly-tip').textContent()).includes('Web only'));
    // Google's search bar stays at the top while you scroll: so does the button.
    await p.evaluate(() => { const f = document.querySelector('form'); f.style.position = 'fixed'; f.style.top = '0'; document.body.style.height = '5000px'; scrollTo(0, 2000); });
    await p.waitForTimeout(100);
    const fbox = await p.locator('form').boundingBox();
    const fbtn = await p.locator('#bc-webonly').boundingBox();
    assert.ok(Math.abs(fbtn.y + 20 - (fbox.y + fbox.height / 2)) < 2 && fbtn.x >= fbox.x + fbox.width, JSON.stringify([fbox, fbtn]));
    assert.deepEqual(p.errors, []);
    await p.route('https://google.evil.com/**', (r) => r.fulfill({ contentType: 'text/html', body: '<p>x</p>' }));
    await p.goto('https://google.evil.com/search?q=x');
    assert.equal(await p.evaluate(() => !!window.__bcWebOnlyInit), false);
  });

  await test('Web only: a remembered switch that also hides ads', async () => {
    const p = await page();
    await p.route('https://www.google.com/**', (r) => r.fulfill({ contentType: 'text/html', headers: { 'Content-Security-Policy': "require-trusted-types-for 'script'" },
      body: '<form><textarea name="q"></textarea></form><div id="tads">Sponsored</div><div id="center_col"><div id="search">results</div></div>' }));
    await p.addInitScript(() => { window.__sent = []; window.chrome = { webview: { postMessage: (m) => window.__sent.push(m) } }; });
    await p.addInitScript({ content: read('webonly.js') });
    // Switched on (remembered): a search without udm becomes web only.
    await p.goto('https://www.google.com/search?q=x');
    await Promise.all([p.waitForNavigation(), p.evaluate(() => window.__bcWebOnly({ accent: '#5b9dff', on: true }))]);
    assert.ok(p.url().includes('udm=14'));
    await p.evaluate(() => window.__bcWebOnly({ accent: '#5b9dff', on: true }));
    assert.equal(await p.getAttribute('#bc-webonly', 'aria-pressed'), 'true');
    assert.equal(await p.locator('#tads').isVisible(), false);   // ads hidden
    // Click: off, remembered, back to normal results.
    await Promise.all([p.waitForNavigation(), p.click('#bc-webonly')]);
    assert.ok((await p.evaluate(() => window.__sent)).includes('suppa-webonly:0') || !p.url().includes('udm=14'));
    assert.ok(!p.url().includes('udm=14'));
    // Google's own Web tab (udm=web) counts as on.
    await p.goto('https://www.google.com/search?q=x&udm=web');
    await p.evaluate(() => window.__bcWebOnly({ on: true }));
    assert.equal(await p.getAttribute('#bc-webonly', 'aria-pressed'), 'true');
    // Images (udm=2) are left alone, even when Web only is on; the button is still there.
    await p.goto('https://www.google.com/search?q=x&udm=2');
    await p.evaluate(() => window.__bcWebOnly({ on: true }));
    assert.ok(p.url().includes('udm=2'));
    assert.equal(await p.getAttribute('#bc-webonly', 'aria-pressed'), 'false');
    assert.deepEqual(p.errors, []);
  });

  await test('i18n.js: English is left alone; another language translates new text too', async () => {
    const p = await page();
    await p.route('https://lang.test/**', (r) => {
      const u = r.request().url();
      if (u.endsWith('/lang.json')) return r.fulfill({ contentType: 'application/json', body: read('lang.json').replace(/^\uFEFF/, '') });
      if (u.endsWith('/i18n.js')) return r.fulfill({ contentType: 'text/javascript', body: read('i18n.js') });
      return r.fulfill({ contentType: 'text/html', body: '<button id="a">Save</button><script src="i18n.js"></script>' });
    });
    await p.goto('https://lang.test/');
    await p.evaluate(() => SuppaI18n.set('en'));
    await p.evaluate(() => { const b = document.createElement('button'); b.id = 'b'; b.textContent = 'Close'; document.body.appendChild(b); });
    await p.waitForTimeout(50);
    assert.equal(await p.textContent('#b'), 'Close');
    await p.evaluate(() => SuppaI18n.set('ru'));
    assert.equal(await p.textContent('#a'), 'Сохранить');
    assert.equal(await p.textContent('#b'), 'Закрыть');
    // Text added after the switch is translated as it appears.
    await p.evaluate(() => { const b = document.createElement('button'); b.id = 'c'; b.textContent = 'Settings'; document.body.appendChild(b); });
    await p.waitForTimeout(50);
    assert.equal(await p.textContent('#c'), 'Настройки');
    // Back to English: as written again.
    await p.evaluate(() => SuppaI18n.set('en'));
    assert.equal(await p.textContent('#a'), 'Save');
    assert.deepEqual(p.errors, []);
  });

  await test('Flash: Ruffle is requested only when Flash content appears', async () => {
    const p = await page();
    const cdn = [];
    await p.route('https://cdn.jsdelivr.net/**', (r) => { cdn.push(r.request().url()); r.abort(); });
    await p.route('https://flash.test/**', (r) => r.fulfill({ contentType: 'text/html', body: '<p>No flash</p><embed src="video.mp4"><object data="doc.pdf"></object>' }));
    await p.addInitScript({ content: 'window.__bcFlashOn = true;\n' + read('flash.js') });
    await p.goto('https://flash.test/');
    await p.waitForTimeout(800);
    assert.equal(cdn.length, 0);
    await p.evaluate(() => { const e = document.createElement('embed'); e.src = 'game.swf'; document.body.appendChild(e); });
    await p.waitForTimeout(800);
    assert.equal(cdn.length, 1);
    assert.ok(cdn[0].includes('@ruffle-rs/ruffle@'));
  });

  await test('media.js: per-tab volume scales the page\'s own volume', async () => {
    const p = await page();
    await p.route('https://m.test/**', (r) => r.fulfill({ contentType: 'text/html', body: '<audio id="a"></audio>' }));
    await p.addInitScript({ content: read('media.js') });
    await p.goto('https://m.test/');
    const v = await p.evaluate(() => { const a = document.getElementById('a'); a.volume = 0.8; window.__suppaVol(0.5); return [a.volume, Object.getOwnPropertyDescriptor(HTMLMediaElement.prototype, 'volume') ? 1 : 0]; });
    assert.equal(v[0], 0.8); // the page still sees what it set
    assert.deepEqual(p.errors, []);
  });

  await test('settings: site permissions list, change one, add a site', async () => {
    const p = await own('settings.html');
    await p.evaluate(() => { location.hash = '#privacy'; });
    await p.evaluate(() => __send({ type: 'perms', kinds: ['camera', 'microphone', 'location', 'notifications', 'popups'], sites: [{ site: 'meet.google.com', camera: 'allow', microphone: 'allow' }, { site: 'spam.example', popups: 'block' }] }));
    await p.waitForTimeout(100);
    assert.equal(await p.locator('#perm-list .perm-site').count(), 2);
    const sel = p.locator('#perm-list .perm-site').nth(1).locator('select[data-kind="popups"]');
    assert.equal(await sel.inputValue(), 'block');
    // The themed drop-down: its button, then the "Allow" row.
    await p.locator('#perm-list .perm-site').nth(1).locator('select[data-kind="popups"] + .dd').click();
    await p.locator('#dd-list div', { hasText: 'Allow' }).click();
    let posted = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'perm' && m.op === 'set');
    assert.deepEqual(posted[0], { cmd: 'perm', op: 'set', site: 'spam.example', kind: 'popups', value: 'allow' });
    // The typed name goes to BrowserCraft, which answers with the clean site name.
    await p.fill('#perm-add', 'https://www.Discord.com/channels/1');
    await p.click('#perm-add-btn');
    posted = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'perm' && m.op === 'check');
    assert.equal(posted[0].site, 'https://www.Discord.com/channels/1');
    await p.evaluate(() => __send({ type: 'perm_site', site: 'discord.com' }));
    assert.equal(await p.locator('#perm-list .perm-site b').first().textContent(), 'discord.com');
    await p.fill('#perm-search', 'meet');
    assert.equal(await p.locator('#perm-list .perm-site').count(), 1);
    assert.deepEqual(p.errors, []);
  });

  await test('menu: tab search finds tabs, closed tabs and history; Enter picks', async () => {
    const p = await own('menu.html', { w: 640, h: 520 });
    await p.evaluate(() => __send({ type: 'show', dark: true, accent: '#5b9dff', radius: 10, colors: {}, items: [
      { id: 0, l: '', sub: [], ctx: [], x: { kind: 'tabsearch', text: {},
        tabs: [{ n: 1, t: 'Inbox', u: 'https://mail.example/', cur: true }, { n: 2, t: 'Rust docs', u: 'https://doc.rust-lang.org/' }],
        closed: [{ n: 3, t: 'Weather today', u: 'https://weather.example/' }],
        hist: [{ n: 4, t: 'Rust playground', u: 'https://play.rust-lang.org/', time: Date.now() }] } },
    ] }));
    await p.waitForTimeout(150);
    assert.equal(await p.locator('.ts-r').count(), 4);
    // Without typing, the first tab that is not this one is chosen.
    assert.equal(await p.locator('.ts-r.sel b').textContent(), 'Rust docs');
    // Typing asks BrowserCraft, which answers with the matching results.
    await p.type('.ts-q', 'rust play');
    const asked = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'act').map((m) => m.data.q);
    assert.equal(asked[asked.length - 1], 'rust play');
    await p.evaluate(() => __send({ type: 'tsresults', q: 'rust', tabs: [], closed: [], hist: [] }));   // late answer: skipped
    assert.equal(await p.locator('.ts-r').count(), 4);
    await p.evaluate(() => __send({ type: 'tsresults', q: 'rust play', tabs: [], closed: [], hist: [{ n: 4, t: 'Rust playground', u: 'https://play.rust-lang.org/', time: Date.now() }] }));
    assert.equal(await p.locator('.ts-r').count(), 1);
    assert.equal(await p.locator('.ts-r mark').first().textContent(), 'Rust');
    await p.keyboard.press('Enter');
    const picks = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'pick');
    assert.deepEqual(picks, [{ cmd: 'pick', id: 4 }]);
    assert.deepEqual(p.errors, []);
  });

  await test('reader mode: article shown, page hidden, closes again', async () => {
    const p = await page();
    const para = '<p>' + 'Browsers turn markup into pixels, one careful step after another. '.repeat(6) + '</p>';
    // A strict page: only its own styles, and Trusted Types (no innerHTML from scripts).
    await p.route('https://news.test/**', (r) => r.fulfill({ contentType: 'text/html', headers: { 'Content-Security-Policy': "style-src 'self'; require-trusted-types-for 'script'" },
      body: '<title>Engines</title><nav>MENU ADS</nav><article><h1>How engines work</h1>' + para.repeat(8) + '<img src="x.png" onerror="window.__ran=1"></article><footer>footer</footer>' }));
    await p.goto('https://news.test/a');
    const js = '(function(){window.__bcReaderOpts={dark:true,bg:"#161616",fg:"#ececec",font:"sans",size:22,text:{}};var module;\n' + read('readability/Readability.js') + '\n' + read('reader.js') + '\n})();';
    await p.evaluate(js);   // like BrowserCraft runs it (not a <script> the page's policy could block)
    await p.waitForTimeout(100);
    assert.equal(await p.evaluate(() => getComputedStyle(document.getElementById('bc-reader')).backgroundColor), 'rgb(22, 22, 22)');
    assert.equal(await p.evaluate(() => document.querySelectorAll('#bc-reader [onerror]').length), 0);
    assert.equal(await p.locator('#bc-reader').count(), 1);
    assert.equal(await p.locator('nav').isVisible(), false);
    assert.ok((await p.locator('#bc-reader .bcr-body').textContent()).includes('careful step'));
    assert.equal(await p.evaluate(() => typeof window.Readability), 'undefined');   // nothing left in the page's globals
    await p.keyboard.press('Escape');
    assert.equal(await p.locator('#bc-reader').count(), 0);
    assert.equal(await p.locator('nav').isVisible(), true);
    assert.equal(await p.evaluate(() => document.adoptedStyleSheets.length), 0);   // its styles are gone too
    assert.deepEqual(p.errors, []);
  });

  await test('settings: ad blocker lists and YouTube / Spotify switches', async () => {
    const p = await own('settings.html');
    await p.evaluate(() => { location.hash = '#privacy'; });
    await p.evaluate(() => __send(Object.assign({ type: 'settings', platform: 'windows', lang: 'en', home: 'x', search: 0, engines: ['Google'], dark: true, accent: '#0078d4', windows_accent: '#0078d4', radius: 10, ui_scale: 100, on_accent: 'auto', tabs_pos: 'top', nav_pos: 'top', saved_pos: 'top', row_order: ['tabs', 'nav', 'saved'], theme: 'dark', tint: '#ff0000', tint_amount: 0, tab_corners: 'auto', corner_shape: 'round', icon_pack: 'line', colors: {}, palette: {}, adblock: true, cookies: true, cookie_mode: 'necessary', passwords: true, autofill: true, saved_bar: true, restore: true, auto_update: true, sleep: 5, discard: 30, allow: [], extensions: [], version: '0.0.0', engine: '1', scripts: 'x', data: 'y', fill_forms: true, offer_save: true, sync_on: false, dl_button: true, player_button: true, fonts: ['Arial'], ui_font: '', text_size: 100, show_donate: true, notifications: true, http_warning: true, google_web_only: false, flash: true }, {
      adblock_options: { yt_skip: true, yt_shorts: false, spotify_ads: true, lists: [
        { id: 'easylist', name: 'EasyList', about: 'The main list of ads', group: 'ads', on: true },
        { id: 'urlhaus', name: 'Malicious URL Blocklist', about: 'Sites that spread malware', group: 'safety', on: false },
      ] } })));
    await p.waitForTimeout(150);
    assert.equal(await p.locator('#ab-lists h3').count(), 2);
    assert.equal(await p.locator('#ab-lists input:checked').count(), 1);
    await p.locator('#ab-lists label', { hasText: 'Malicious' }).locator('input').check();
    await p.click('label.sw:has(#yt_shorts)');
    const sets = (await p.evaluate(() => window.__posted)).filter((m) => m.cmd === 'set');
    assert.ok(sets.some((m) => m.key === 'adblock_list' && m.value.id === 'urlhaus' && m.value.on === true), JSON.stringify(sets));
    assert.ok(sets.some((m) => m.key === 'yt_shorts' && m.value === true));
    assert.deepEqual(p.errors, []);
  });

  await test('Spotify: an ad is muted and skipped once, the sound comes back after it', async () => {
    const p = await page();
    await p.route('https://open.spotify.com/**', (r) => r.fulfill({ contentType: 'text/html', body:
      '<div data-testid="now-playing-widget" aria-label="Now playing: Song"><div data-testid="context-item-info-title"><a href="/track/1">Song</a></div></div>'
      + '<button data-testid="control-button-skip-forward" onclick="window.__skips=(window.__skips||0)+1">next</button>'
      + '<div data-testid="ad-banner">AD</div>' }));
    await p.addInitScript({ content: read('spotify.js') });
    await p.goto('https://open.spotify.com/');
    await p.evaluate(() => { const a = document.createElement('audio'); a.id = 'au'; document.body.appendChild(a); window.__a = a; });
    assert.equal(await p.locator('[data-testid="ad-banner"]').isVisible(), false);
    // An ad starts.
    await p.evaluate(() => document.querySelector('[data-testid="now-playing-widget"]').setAttribute('aria-label', 'Advertisement'));
    await p.waitForTimeout(800);
    assert.equal(await p.evaluate(() => window.__a.muted), true);
    assert.equal(await p.evaluate(() => window.__skips), 1);   // once, not every check
    // The song is back.
    await p.evaluate(() => document.querySelector('[data-testid="now-playing-widget"]').setAttribute('aria-label', 'Now playing: Song'));
    await p.waitForTimeout(500);
    assert.equal(await p.evaluate(() => window.__a.muted), false);
    assert.deepEqual(p.errors, []);
  });

  await test('YouTube: Shorts hidden only when chosen', async () => {
    for (const shorts of [false, true]) {
      const p = await page();
      await p.route('https://www.youtube.com/**', (r) => r.fulfill({ contentType: 'text/html', body: '<ytd-reel-shelf-renderer id="sh">Shorts</ytd-reel-shelf-renderer><p>video</p>' }));
      await p.addInitScript({ content: `window.__bcYT = { skip: true, shorts: ${shorts} };\n` + read('youtube.js') });
      await p.goto('https://www.youtube.com/');
      assert.equal(await p.locator('#sh').isVisible(), !shorts);
      assert.deepEqual(p.errors, []);
    }
  });

  await test('YouTube: ads and the ad-blocker pop-up taken out of the player data (when pruning is on)', async () => {
    const data = { videoDetails: { videoId: 'x' }, adPlacements: [1], adSlots: [2], playerAds: [3], adBreakHeartbeatParams: 'h' };
    for (const prune of [true, false]) {
      const p = await page();
      await p.route('https://www.youtube.com/**', (r) => {
        if (r.request().url().includes('/youtubei/v1/player')) return r.fulfill({ contentType: 'application/json', body: JSON.stringify(data) });
        r.fulfill({ contentType: 'text/html', body: `<script>var ytInitialPlayerResponse = ${JSON.stringify(data)};</script><p>video</p>` });
      });
      await p.addInitScript({ content: `window.__bcYT = { skip: true, shorts: false, prune: ${prune} };\n` + read('youtube.js') });
      await p.goto('https://www.youtube.com/watch?v=x');
      const got = await p.evaluate(async () => {
        const keys = (o) => Object.keys(o).sort().join(',');
        const j = await (await fetch('/youtubei/v1/player', { method: 'POST' })).json();
        const t = JSON.parse(await (await fetch('/youtubei/v1/player')).text());
        const nested = JSON.parse(JSON.stringify([{ playerResponse: { adPlacements: [1], streamingData: {} } }]));
        return {
          first: keys(window.ytInitialPlayerResponse), json: keys(j), text: keys(t), nested: keys(nested[0].playerResponse),
          native: Function.prototype.toString.call(JSON.parse).includes('[native code]') && JSON.parse.name === 'parse',
          plain: JSON.stringify(JSON.parse('{"a":[1,{"b":2}],"c":"adPlacements"}')),
          popup: keys(JSON.parse('{"auxiliaryUi":{"messageRenderers":{"enforcementMessageViewModel":{},"x":1}}}').auxiliaryUi.messageRenderers),
        };
      });
      const all = 'adBreakHeartbeatParams,adPlacements,adSlots,playerAds,videoDetails';
      const want = prune ? 'videoDetails' : all;
      assert.deepEqual([got.first, got.json, got.text], [want, want, want]);
      assert.equal(got.nested, prune ? 'streamingData' : 'adPlacements,streamingData');
      assert.equal(got.native, true);
      assert.equal(got.plain, '{"a":[1,{"b":2}],"c":"adPlacements"}');
      assert.equal(got.popup, prune ? 'x' : 'enforcementMessageViewModel,x');
      assert.deepEqual(p.errors, []);
    }
  });

  await test('YouTube: the wall - video loaded again (as it is, then the channel-page way), what is left of the wall cleared, abnormality report dropped, 17 s wait cut, stitched ad jumped', async () => {
    for (const prune of [true, false]) {
      const p = await page();
      await p.route('https://www.youtube.com/**', (r) => r.fulfill({ contentType: 'text/html', body: '<p>video</p>' }));
      await p.addInitScript({ content: `window.__bcYT = { skip: true, shorts: false, prune: ${prune} };\n` + read('youtube.js') });
      await p.goto('https://www.youtube.com/watch?v=abc&t=7');
      const got = await p.evaluate(async () => {
        const req = () => ({ context: { client: { clientName: 'WEB', hl: 'en' } }, attestationRequest: { x: 1 }, videoId: 'abc' });
        const asked = () => { const b = JSON.parse(JSON.stringify(req())); return b.params || b.context.client.clientScreen || 'plain'; };
        const first = asked();
        const other = JSON.stringify({ context: { client: { clientName: 'WEB' } }, browseId: 'x' });
        const spaced = JSON.stringify({ a: 1 }, null, 1);
        const native = Function.prototype.toString.call(JSON.stringify).includes('[native code]');
        // A player that shows the wall until told otherwise (the way it comes to signed-in
        // users: an error with an enforcement message), and the page around it.
        const wall = { playabilityStatus: { status: 'ERROR', errorScreen: { enforcementMessageViewModel: { title: 'Ad blockers violate the Terms of Service' } } } };
        const flexy = document.createElement('ytd-watch-flexy');
        flexy.setAttribute('player-unavailable', '');
        flexy.innerHTML = '<div id="error-screen"><ytd-enforcement-message-view-model>wall</ytd-enforcement-message-view-model></div>';
        document.body.appendChild(flexy);
        const errScreen = flexy.querySelector('#error-screen');
        const stillWall = () => flexy.hasAttribute('player-unavailable') || !errScreen.hidden;
        const ok = { playabilityStatus: { status: 'OK' }, videoDetails: { videoId: 'abc' } };
        const pl = document.createElement('div');
        pl.id = 'movie_player';
        let resp = wall;
        const loads = [];
        let seek = null;
        let stats = { debug_info: 'normal' };
        pl.getPlayerResponse = () => resp;
        pl.loadVideoById = (id, start) => loads.push([id, start, asked()]);
        pl.getStatsForNerds = () => stats;
        pl.getProgressState = () => ({ duration: 15, current: 1 });
        pl.seekTo = (t) => { seek = t; };
        document.body.appendChild(pl);
        const wait = (ms) => new Promise((r) => setTimeout(r, ms));
        await wait(1300);
        const afterOne = loads.length;
        await wait(4300);
        const afterTwo = loads.length;
        const wallWhileError = stillWall();
        resp = ok;
        await wait(1200);
        const wallAfterOk = stillWall();
        stats = { debug_info: 'SSAP, AD 1' };
        await wait(1200);
        // The abnormality callback is dropped, other callbacks run.
        let flagged = false, plain = false;
        await Promise.resolve().then(function () { /* onAbnormalityDetected */ flagged = true; });
        await Promise.resolve().then(() => { plain = true; });
        // The 17 s wait with the browser's own (bound) function.
        const t0 = Date.now();
        const waited = await new Promise((r) => setTimeout(Function.prototype.bind.call(r, null, 0), 17000) && setTimeout(() => r(-1), 1500)).then(() => Date.now() - t0);
        return { first, other, spaced, native, afterOne, afterTwo, wallWhileError, wallAfterOk, loads, final: loads.length, seek, flagged, plain, waited };
      });
      assert.equal(got.other, '{"context":{"client":{"clientName":"WEB"}},"browseId":"x"}');
      assert.equal(got.spaced, '{\n "a": 1\n}');
      assert.equal(got.native, true);
      assert.equal(got.plain, true);
      if (prune) {
        assert.equal(got.first, 'plain');
        assert.equal(got.afterOne, 1);
        assert.equal(got.afterTwo, 2);
        assert.deepEqual(got.loads, [['abc', 7, 'plain'], ['abc', 7, 'CHANNEL']]);
        assert.equal(got.wallWhileError, true);
        assert.equal(got.wallAfterOk, false);
        assert.equal(got.flagged, false);
        assert.ok(got.waited < 1000, 'waited ' + got.waited);
      } else {
        assert.equal(got.first, 'plain');
        assert.deepEqual(got.loads, []);
        assert.equal(got.wallAfterOk, true);
        assert.equal(got.flagged, true);
        assert.ok(got.waited >= 1400, 'waited ' + got.waited);
      }
      assert.equal(got.seek, 15);   // the stitched ad is jumped over (ad skipping is on)
      assert.deepEqual(p.errors, []);
    }
  });

  await browser.close();
  console.log(failed ? `\n${failed} test(s) failed` : '\nall page tests passed');
  process.exit(failed ? 1 : 0);
})();
