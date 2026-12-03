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

  // BrowserCraft calls this when the setting is on.
  window.__bcUnlock = function () {
    if (ran) return;
    ran = true;
    const url = new URL(location.href);
    const p = url.searchParams;
    if (p.get('q') && !p.has('bc_unlocked')) {
      let changed = false;
      for (const [k, v] of [['filter', '0'], ['pws', '0'], ['nfpr', '1']]) {
        if (!p.has(k)) { p.set(k, v); changed = true; }
      }
      if (changed) {
        p.set('bc_unlocked', '1');   // only once per search
        location.replace(url.toString());
        return;
      }
    }
    webOnly(url);
    notices();
  };

  function webOnly(url) {
    if (url.searchParams.get('udm') === '14' || document.getElementById('bc-webonly')) return;
    const u = new URL(url.toString());
    u.searchParams.set('udm', '14');
    const a = document.createElement('a');
    a.id = 'bc-webonly';
    a.href = u.toString();
    a.textContent = 'Web only';
    a.title = 'Plain web results, without AI Overview (BrowserCraft)';
    a.style.cssText = STYLE + 'display:inline-block;margin:8px 0 4px;padding:4px 14px;border:1px solid #9aa0a6;border-radius:16px;color:inherit;text-decoration:none;';
    const box = document.getElementById('center_col') || document.getElementById('search') || document.body;
    box.parentNode.insertBefore(a, box);
  }

  // Google's footer: "...we have removed N results... read more at LumenDatabase.org".
  function notices() {
    const links = [...document.querySelectorAll('a[href*="lumendatabase.org/notices/"], a[href*="chillingeffects.org/notices/"]')].map((a) => a.href);
    const list = [...new Set(links)].slice(0, 8);
    if (list.length) toApp('suppa-unlock:' + JSON.stringify({ notices: list }));
  }

  const link = (href, text) => {
    const a = document.createElement('a');
    a.href = href;
    a.textContent = text;
    a.rel = 'noopener noreferrer';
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
    // The requests themselves (opened like any page, in a new tab).
    if (!sites.length) {
      notices.forEach((u, i) => {
        const row = document.createElement('div');
        row.style.cssText = 'margin:3px 0;';
        row.appendChild(link(u, 'Request ' + (i + 1) + ' at Lumen (no. ' + u.split('/').pop() + ')'));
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
  };

  const hello = () => toApp('suppa-unlock-hello');
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', hello, { once: true });
  else hello();
})();
