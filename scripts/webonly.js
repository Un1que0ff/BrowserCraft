// BrowserCraft - "Web only" on Google (Settings -> Start and search -> Web only
// on Google). On Google's result pages, a button next to the search box
// switches to plain web results (udm=14: no AI Overview, no ads), and
// BrowserCraft remembers it: while it is on, every Google search shows web
// results only. In BrowserCraft's accent colour, with an explanation on hover.
// The idea of a button for it comes from "New Google Unlocked" by momenbasel
// (github.com/momenbasel/new-google-unlocked). This is BrowserCraft's own code.
// Edit, then press "Update" in the browser.
(function () {
  if (window.top !== window || window.__bcWebOnlyInit) return;
  if (!/^(www\.)?google\.(com|cat|[a-z]{2}|co\.[a-z]{2}|com\.[a-z]{2})$/.test(location.hostname) || location.pathname !== '/search') return;
  window.__bcWebOnlyInit = true;
  const toApp = (m) => {
    try {
      if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(m);
      else window.webkit.messageHandlers.suppa.postMessage(m);
    } catch (e) {}
  };
  let ran = false, accent = '#5b9dff', ink = '#ffffff';

  // BrowserCraft calls this with its colours and the remembered choice.
  window.__bcWebOnly = function (opt) {
    if (ran) return;
    ran = true;
    opt = opt || {};
    if (/^#[0-9a-f]{6}$/i.test(opt.accent || '')) accent = opt.accent;
    if (/^#[0-9a-f]{6}$/i.test(opt.ink || '')) ink = opt.ink;
    const url = new URL(location.href);
    const p = url.searchParams;
    // Switched on: a search on the "All" tab (no udm / tbm yet) becomes web only.
    if (opt.on && p.get('q') && !p.has('udm') && !p.has('tbm')) {
      p.set('udm', '14');
      location.replace(url.toString());
      return;
    }
    button(url);
  };

  const tint = (hex, a) => {
    const n = parseInt(hex.slice(1), 16);
    return 'rgba(' + (n >> 16) + ',' + ((n >> 8) & 255) + ',' + (n & 255) + ',' + a + ')';
  };
  function searchBox() {
    const q = document.querySelector('textarea[name="q"], input[name="q"]');
    return q && (q.closest('form') || q.parentElement);
  }

  // Google's ads ("Sponsored" at the top and bottom, shopping and side ads): hidden while on.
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

  function button(url) {
    if (document.getElementById('bc-webonly')) return;
    // On for plain web results: Google's own "Web" tab is udm=web now (it was udm=14).
    const on = url.searchParams.get('udm') === '14' || url.searchParams.get('udm') === 'web';
    const u = new URL(url.toString());
    u.searchParams.delete('tbm');
    if (on) u.searchParams.delete('udm'); else u.searchParams.set('udm', '14');
    const text = on
      ? 'Web only is on: plain web results, without AI Overview and ads, for every search. Click to turn it off (BrowserCraft remembers it)'
      : 'Web only: plain web results, without AI Overview and ads. Click to turn it on for every search (BrowserCraft remembers it)';

    const b = document.createElement('a');
    b.id = 'bc-webonly';
    b.href = u.toString();
    b.setAttribute('aria-label', text);
    b.setAttribute('aria-pressed', on ? 'true' : 'false');
    b.style.cssText = 'position:fixed;z-index:1000;display:inline-flex;align-items:center;justify-content:center;width:40px;height:40px;'
      + 'border-radius:50%;text-decoration:none;cursor:pointer;color:' + (on ? ink : accent) + ';background:' + (on ? accent : 'transparent') + ';';
    // The icon (built as elements: Google's pages refuse HTML text from scripts).
    const NS = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(NS, 'svg');
    for (const [k, v] of [['viewBox', '0 0 24 24'], ['width', '22'], ['height', '22'], ['fill', 'none'], ['stroke', 'currentColor'],
      ['stroke-width', '1.8'], ['stroke-linecap', 'round'], ['stroke-linejoin', 'round']]) svg.setAttribute(k, v);
    for (const d of ['M7 3.5h7.5L19 8v12.5H7z', 'M14.5 3.5V8H19M10 12h6M10 15h6M10 18h4']) {
      const path = document.createElementNS(NS, 'path');
      path.setAttribute('d', d);
      svg.appendChild(path);
    }
    b.appendChild(svg);

    const tip = document.createElement('div');
    tip.id = 'bc-webonly-tip';
    tip.style.cssText = 'position:fixed;z-index:1001;display:none;max-width:280px;padding:6px 10px;border-radius:4px;'
      + 'background:#3c4043;color:#fff;font:12px/1.4 arial,sans-serif;box-shadow:0 1px 3px rgba(0,0,0,.3);pointer-events:none;';
    tip.textContent = text;
    b.addEventListener('mouseenter', () => {
      b.style.background = on ? accent : tint(accent, 0.16);
      tip.style.display = 'block';
      const r = b.getBoundingClientRect();
      const w = tip.offsetWidth;
      tip.style.left = Math.round(Math.max(8, Math.min(innerWidth - w - 8, r.left + r.width / 2 - w / 2))) + 'px';
      tip.style.top = Math.round(r.bottom + 8) + 'px';
    });
    b.addEventListener('mouseleave', () => { b.style.background = on ? accent : 'transparent'; tip.style.display = 'none'; });
    b.addEventListener('click', (e) => {
      e.preventDefault();
      tip.style.display = 'none';
      toApp('suppa-webonly:' + (on ? '0' : '1'));
      location.href = u.toString();
    });

    const box = searchBox();
    if (box) {
      document.body.appendChild(b);
      // Fixed to the window, next to the box: Google's search bar stays at the
      // top while you scroll, and the button stays next to it (never out of the window).
      const place = () => {
        const r = box.getBoundingClientRect();
        b.style.left = Math.round(Math.max(0, Math.min(r.right + 8, innerWidth - 48))) + 'px';
        b.style.top = Math.round(r.top + r.height / 2 - 20) + 'px';
      };
      let placing = false;
      const soon = () => {
        if (placing) return;
        placing = true;
        requestAnimationFrame(() => { placing = false; place(); });
      };
      place();
      addEventListener('resize', soon);
      addEventListener('scroll', soon, { passive: true });
      try { new ResizeObserver(soon).observe(box); } catch (e) {}
    } else {
      // No search box found: above the results instead.
      b.style.position = 'static';
      b.style.margin = '6px 0';
      const col = document.getElementById('center_col') || document.getElementById('search') || document.body;
      col.insertBefore(b, col.firstChild);
    }
    document.body.appendChild(tip);
    if (on) hideAds();
  }

  const hello = () => toApp('suppa-webonly-hello');
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', hello, { once: true });
  else hello();
})();
