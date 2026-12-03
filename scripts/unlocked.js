// BrowserCraft - "Unlock Google search results" (Settings -> Start and search,
// off by default). Runs on Google's result pages only, and only does something
// when BrowserCraft answers that the setting is on:
//  * runs the search once more with filter=0 (no "omitted similar results"),
//    pws=0 (not personalised) and nfpr=1 (no silent "search instead for");
//  * adds a "Web only" button (udm=14: plain web results, no AI Overview);
//  * lists the sites Google removed after copyright (DMCA) requests, read by
//    BrowserCraft from the public notices Google links at lumendatabase.org,
//    with Wayback Machine and archive.ph links.
// Idea: "New Google Unlocked" by momenbasel (github.com/momenbasel/new-google-unlocked),
// based on "Google Unlocked" by Ibit (github.com/Ibit-to/google-unlocked).
// This is BrowserCraft's own code. Edit, then press "Update" in the browser.
(function () {
  if (window.top !== window || window.__bcUnlockInit) return;
  if (!/^(www\.)?google\.(com|cat|[a-z]{2}|co\.[a-z]{2}|com\.[a-z]{2})$/.test(location.hostname) || location.pathname !== '/search') return;
  window.__bcUnlockInit = true;
  const toApp = (m) => {
    try {
      if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(m);
      else window.webkit.messageHandlers.suppa.postMessage(m);
    } catch (e) {}
  };
  const STYLE = 'font: 14px/1.5 arial, sans-serif;';
  let ran = false;

  // BrowserCraft calls this when the setting is on ({accent, ink}: its colours).
  window.__bcUnlock = function (opt) {
    if (ran) return;
    ran = true;
    if (opt && /^#[0-9a-f]{6}$/i.test(opt.accent || '')) accent = opt.accent;
    if (opt && /^#[0-9a-f]{6}$/i.test(opt.ink || '')) ink = opt.ink;
    webOnlyOn = !!(opt && opt.webOnly);
    const url = new URL(location.href);
    const p = url.searchParams;
    if (p.get('q') && !p.has('bc_unlocked')) {
      let changed = false;
      for (const [k, v] of [['filter', '0'], ['pws', '0'], ['nfpr', '1']]) {
        if (!p.has(k)) { p.set(k, v); changed = true; }
      }
      // "Web only" switched on: plain web results (only on the "All" tab, not Images, Videos...).
      if (webOnlyOn && !p.has('udm') && !p.has('tbm')) { p.set('udm', '14'); changed = true; }
      if (changed) {
        p.set('bc_unlocked', '1');   // only once per search
        location.replace(url.toString());
        return;
      }
    }
    webOnly(url);
    notices();
  };

  // ---- BrowserCraft's buttons next to Google's search box ----
  // Round icon buttons like Google's own (microphone, Lens), each with an
  // explanation when you hover it.
  // Icon shapes (built as elements: Google's pages refuse HTML text from scripts).
  const ICONS = {
    web: [['path', { d: 'M7 3.5h7.5L19 8v12.5H7z' }], ['path', { d: 'M14.5 3.5V8H19M10 12h6M10 15h6M10 18h4' }]],
    shield: [['path', { d: 'M12 3l7 3v5.5c0 4.4-3 7.8-7 9.5-4-1.7-7-5.1-7-9.5V6z' }], ['path', { d: 'M9 12l2 2 4-4' }]],
    unlock: [['rect', { x: '5', y: '11', width: '14', height: '10', rx: '2' }], ['path', { d: 'M8.5 11V7.5a3.5 3.5 0 0 1 6.8-1.2' }]],
  };
  // BrowserCraft's accent colour (Settings -> Appearance), from __bcUnlock.
  let accent = '#5b9dff';
  const tint = (hex, a) => {
    const n = parseInt(hex.slice(1), 16);
    return 'rgba(' + (n >> 16) + ',' + ((n >> 8) & 255) + ',' + (n & 255) + ',' + a + ')';
  };
  let tools = null, tip = null, ink = '#ffffff', webOnlyOn = false;
  function searchBox() {
    const q = document.querySelector('textarea[name="q"], input[name="q"]');
    return q && (q.closest('form') || q.parentElement);
  }
  function place() {
    const box = searchBox();
    if (!tools || !box) return;
    // Fixed to the window, at the box's place now: Google's search bar stays
    // at the top while you scroll, and the buttons stay next to it.
    const r = box.getBoundingClientRect();
    // Never out of the window (a narrow window, a wide box): then over the box's end.
    tools.style.left = Math.round(Math.max(0, Math.min(r.right + 8, innerWidth - tools.offsetWidth - 8))) + 'px';
    tools.style.top = Math.round(r.top + r.height / 2 - 20) + 'px';
  }
  let placing = false;
  const placeSoon = () => {
    if (placing) return;
    placing = true;
    requestAnimationFrame(() => { placing = false; place(); });
  };
  function toolbar() {
    if (tools) return tools;
    const box = searchBox();
    tools = document.createElement('div');
    tools.id = 'bc-unlock-tools';
    tools.style.cssText = 'position:fixed;z-index:1000;display:flex;gap:2px;align-items:center;color:' + accent + ';';
    if (!box) {
      // No search box found: the buttons go above the results instead.
      tools.style.position = 'static';
      tools.style.margin = '6px 0';
      const col = document.getElementById('center_col') || document.getElementById('search') || document.body;
      col.insertBefore(tools, col.firstChild);
    } else {
      document.body.appendChild(tools);
      place();
      addEventListener('resize', placeSoon);
      addEventListener('scroll', placeSoon, { passive: true });
      try { new ResizeObserver(placeSoon).observe(box); } catch (e) {}
    }
    tip = document.createElement('div');
    tip.id = 'bc-unlock-tip';
    tip.style.cssText = 'position:fixed;z-index:1001;display:none;max-width:280px;padding:6px 10px;border-radius:4px;'
      + 'background:#3c4043;color:#fff;font:12px/1.4 arial,sans-serif;box-shadow:0 1px 3px rgba(0,0,0,.3);pointer-events:none;';
    document.body.appendChild(tip);
    return tools;
  }
  function showTip(el, text) {
    const r = el.getBoundingClientRect();
    tip.textContent = text;
    tip.style.display = 'block';
    const w = tip.offsetWidth;
    tip.style.left = Math.round(Math.max(8, Math.min(innerWidth - w - 8, r.left + r.width / 2 - w / 2))) + 'px';
    tip.style.top = Math.round(r.bottom + 8) + 'px';
  }
  // One button: an icon link (opened in a new tab if `newTab`), a hover text, maybe a dot or a number.
  function button(id, icon, href, text, opts) {
    opts = opts || {};
    let b = document.getElementById(id);
    if (b) b.remove();
    b = document.createElement('a');
    b.id = id;
    b.href = href;
    b.setAttribute('aria-label', text);
    if (opts.newTab) { b.target = '_blank'; b.rel = 'noopener noreferrer'; }
    b.style.cssText = 'position:relative;display:inline-flex;align-items:center;justify-content:center;width:40px;height:40px;'
      + 'border-radius:50%;color:inherit;text-decoration:none;cursor:pointer;';
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('width', '22');
    svg.setAttribute('height', '22');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.8');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    for (const [tag, attrs] of ICONS[icon]) {
      const el = document.createElementNS('http://www.w3.org/2000/svg', tag);
      for (const k in attrs) el.setAttribute(k, attrs[k]);
      svg.appendChild(el);
    }
    b.appendChild(svg);
    if (opts.badge) {
      const d = document.createElement('span');
      d.textContent = opts.badge === true ? '' : String(opts.badge);
      d.style.cssText = 'position:absolute;top:4px;right:2px;min-width:8px;height:' + (opts.badge === true ? '8px' : '16px') + ';padding:0 ' + (opts.badge === true ? '0' : '4px') + ';'
        + 'border-radius:8px;background:' + accent + ';color:' + ink + ';font:bold 10px/16px arial,sans-serif;text-align:center;';
      b.appendChild(d);
    }
    b.addEventListener('mouseenter', () => { b.style.background = tint(accent, 0.16); showTip(b, text); });
    b.addEventListener('mouseleave', () => { b.style.background = ''; tip.style.display = 'none'; });
    if (opts.onClick) b.addEventListener('click', (e) => { e.preventDefault(); tip.style.display = 'none'; opts.onClick(); });
    toolbar().appendChild(b);
    place();
    return b;
  }

  // Google's ads in the results ("Sponsored" at the top and bottom, shopping
  // and side ads): hidden while Web only is on.
  const ADS = ['#tads', '#tadsb', '#bottomads', '#taw [data-text-ad]', 'div[data-text-ad]', '.commercial-unit-desktop-top',
    '.commercial-unit-desktop-rhs', '.cu-container', '.pla-unit', 'div[data-pla]', '[aria-label="Ads"]', '[aria-label="Sponsored"]'];
  function hideAds() {
    // One rule per selector: one Google does not have can't cancel the others.
    const css = ADS.map((x) => x + '{display:none!important}').join('\n');
    try {
      const sheet = new CSSStyleSheet();   // allowed by Google's page rules, unlike a <style> tag
      sheet.replaceSync(css);
      document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    } catch (e) {
      const st = document.createElement('style');
      st.textContent = css;
      (document.head || document.documentElement).appendChild(st);
    }
  }

  // "Web only" (udm=14: plain web results, no AI Overview) as a switch that
  // BrowserCraft remembers: on, every Google search shows web results only.
  // Filled with the accent colour while on.
  function webOnly(url) {
    if (document.getElementById('bc-webonly')) return;
    // Always there (Google adds its own udm=... to more and more pages); on
    // only for plain web results. Off -> web results; on -> back to normal.
    const p = url.searchParams;
    // Google's own "Web" tab is udm=web now (it was udm=14).
    const on = p.get('udm') === '14' || p.get('udm') === 'web';
    const u = new URL(url.toString());
    u.searchParams.delete('tbm');
    if (on) u.searchParams.delete('udm'); else u.searchParams.set('udm', '14');
    const text = on
      ? 'Web only is on: plain web results, without AI Overview and ads, for every search. Click to turn it off (BrowserCraft remembers it)'
      : 'Web only: plain web results, without AI Overview and ads. Click to turn it on for every search (BrowserCraft remembers it)';
    const b = button('bc-webonly', 'web', u.toString(), text, {
      onClick: () => {
        toApp('suppa-unlock-webonly:' + (on ? '0' : '1'));
        location.href = u.toString();
      },
    });
    b.setAttribute('aria-pressed', on ? 'true' : 'false');
    if (on) hideAds();
    if (on) {
      b.style.background = accent;
      b.style.color = ink;
      b.addEventListener('mouseleave', () => { b.style.background = accent; });
    }
  }

  // Google's footer: "...we have removed N results... read more at LumenDatabase.org".
  function notices() {
    const links = [...document.querySelectorAll('a[href*="lumendatabase.org/notices/"], a[href*="chillingeffects.org/notices/"]')].map((a) => a.href);
    const list = [...new Set(links)].slice(0, 8);
    // The page's languages too: Lumen's pass is only valid with the same languages header.
    if (list.length) toApp('suppa-unlock:' + JSON.stringify({ notices: list, langs: [...(navigator.languages || [])].slice(0, 10) }));
  }

  const link = (href, text, newTab) => {
    const a = document.createElement('a');
    a.href = href;
    a.textContent = text;
    a.rel = 'noopener noreferrer';
    if (newTab) a.target = '_blank';
    a.style.cssText = 'margin-right:12px;';
    return a;
  };

  // The sites named in the notices (from BrowserCraft, checked there).
  // sites: named in the notices; info.notices: the notices at Lumen;
  // info.botCheck: Lumen answered BrowserCraft with its bot check instead.
  window.__bcUnlockShow = function (sites, info) {
    if (!Array.isArray(sites) || document.getElementById('bc-unlocked')) return;
    info = info || {};
    const notices = (Array.isArray(info.notices) ? info.notices : []).filter((u) => typeof u === 'string' && /^https:\/\/lumendatabase\.org\/notices\/\d+$/.test(u));
    const box = document.createElement('div');
    box.id = 'bc-unlocked';
    box.style.cssText = STYLE + 'margin:24px 0;padding:14px 18px;border:1px solid #9aa0a6;border-radius:12px;max-width:650px;';
    const h = document.createElement('div');
    h.style.cssText = 'font-weight:bold;margin-bottom:8px;';
    h.textContent = sites.length
      ? 'Removed from these results after copyright requests (' + sites.length + ')'
      : info.botCheck
        ? 'Google removed results here after copyright requests. Lumen, where the requests are kept, asks visitors to pass a bot check first. Open one request below and pass it: from then on BrowserCraft lists the removed sites here again (until Lumen asks again).'
        : notices.length
          ? 'Google removed results here after copyright requests; the requests did not name the sites. You can read them at Lumen:'
          : 'Google removed results here after copyright requests; the notices did not name the sites.';
    box.appendChild(h);
    if (!sites.length && info.botCheck && notices.length) {
      button('bc-lumen', 'shield', notices[0], 'Google removed results here after copyright requests. Click to pass Lumen\'s bot check once in a new tab: then BrowserCraft comes back here and lists the removed sites.', { newTab: true, badge: true });
    }
    // The requests themselves (opened like any page, in a new tab).
    if (!sites.length) {
      notices.forEach((u, i) => {
        const row = document.createElement('div');
        row.style.cssText = 'margin:3px 0;';
        row.appendChild(link(u, 'Request ' + (i + 1) + ' at Lumen (no. ' + u.split('/').pop() + ')', true));
        box.appendChild(row);
      });
    }
    for (const s of sites) {
      if (typeof s !== 'string' || !/^[A-Za-z0-9.-]+\.[A-Za-z]{2,}([/?#][^\s"'<>]*)?$/.test(s)) continue;
      const row = document.createElement('div');
      row.style.cssText = 'margin:3px 0;word-break:break-all;';
      row.appendChild(link('https://' + s, s));
      row.appendChild(link('https://web.archive.org/web/*/' + s + '*', 'Wayback'));
      row.appendChild(link('https://archive.ph/' + s, 'archive.ph'));
      box.appendChild(row);
    }
    const note = document.createElement('div');
    note.style.cssText = 'margin-top:8px;opacity:.7;font-size:12px;';
    note.textContent = 'Shown by BrowserCraft (Settings → Start and search). Only open what you are allowed to.';
    box.appendChild(note);
    const at = document.getElementById('botstuff') || document.getElementById('center_col') || document.body;
    at.appendChild(box);
    // Next to the search box: how many sites were removed; a click goes to the list.
    if (sites.length) {
      button('bc-removed', 'unlock', '#bc-unlocked', sites.length + ' results Google removed after copyright requests: click to see them (BrowserCraft)', {
        badge: sites.length, onClick: () => box.scrollIntoView({ behavior: 'smooth', block: 'center' }),
      });
    }
  };

  // Lumen asks for its bot check: a shield button next to the search box.
  // Once you pass the check in the tab it opens, BrowserCraft closes that tab,
  // comes back here and calls __bcUnlockRetry: the removed sites are read again,
  // now with Lumen's pass.
  window.__bcUnlockRetry = function () {
    for (const id of ['bc-unlocked', 'bc-lumen', 'bc-removed']) {
      const e = document.getElementById(id);
      if (e) e.remove();
    }
    notices();
  };

  const hello = () => toApp('suppa-unlock-hello');
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', hello, { once: true });
  else hello();
})();
