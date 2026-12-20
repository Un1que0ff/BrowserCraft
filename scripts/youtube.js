// BrowserCraft - YouTube ad blocker. Runs on youtube.com when the ad blocker
// is on for it. It is the only thing that does: on YouTube the filter lists
// block nothing, hide nothing and change no script (adblock.rs, youtube_mode),
// because YouTube shows its "Ad blockers violate YouTube's Terms of Service"
// wall when it notices something missing. Instead:
//  * if YouTube answers with its wall, the video is loaded again through the
//    player (as it is, then the way YouTube plays it on a channel page, where
//    there are no ads, then two more ways), and what is left of the wall goes;
//  * ads that still come in the player's data are taken out before the player
//    reads them, and the player's "abnormality" report (which shows the wall) is dropped;
//  * a video ad that still comes is muted, jumped to its end and its "Skip" button clicked -
//    with a real (trusted) mouse click from BrowserCraft, because YouTube ignores
//    clicks made by scripts on that button;
//  * ad slots in the feed, search, next to videos and over the player are hidden;
//  * Shorts are hidden, if you chose that.
// Settings -> Privacy -> Ad blocker -> YouTube. BrowserCraft puts window.__bcYT
// ({skip, shorts, prune}) in front of this file.
// Edit, then press "Update" in the browser.
(function () {
  if (window.__suppaYT) return;
  window.__suppaYT = true;
  if (!/(^|\.)youtube\.com$/.test(location.hostname) || window.top !== window) return;
  const OPT = Object.assign({ skip: true, shorts: false, prune: true }, window.__bcYT || {});
  const YT = {}; // the wall helpers (below), when pruning is on

  // The ads in the player's data (adPlacements, adSlots, playerAds...), taken out
  // as YouTube's code reads the data: from JSON.parse and Response.json (the player
  // and page requests) and from ytInitialPlayerResponse (the first video, set by an
  // inline script). Without them the player asks for no ad. This is the idea of
  // ReVanced (github.com/ReVanced) and of uBlock Origin's json-prune scriptlets
  // (github.com/gorhill/uBlock), written anew for BrowserCraft.
  if (OPT.prune) {
    const KEYS = ['adPlacements', 'adSlots', 'playerAds', 'adBreakHeartbeatParams'];
    const has = Object.prototype.hasOwnProperty;
    const strip = (o) => {
      if (!o || typeof o !== 'object') return;
      for (const k of KEYS) if (has.call(o, k)) delete o[k];
      // The "Ad blockers are not allowed" pop-up over the player, if it comes anyway.
      try {
        const m = o.auxiliaryUi && o.auxiliaryUi.messageRenderers;
        if (m && has.call(m, 'enforcementMessageViewModel')) delete m.enforcementMessageViewModel;
      } catch (e) {}
    };
    // A player response, or one inside (playerResponse, [].playerResponse).
    const clean = (o) => {
      if (!o || typeof o !== 'object') return o;
      try {
        if (Array.isArray(o)) {
          for (const x of o) if (x && typeof x === 'object') strip(x.playerResponse);
        } else {
          strip(o);
          strip(o.playerResponse);
        }
      } catch (e) {}
      return o;
    };
    // Wrapped with a Proxy, so the functions still look like the browser's own.
    const after = (obj, name, then) => {
      try {
        const orig = obj[name];
        if (typeof orig !== 'function') return;
        obj[name] = new Proxy(orig, { apply: (f, self, args) => then(Reflect.apply(f, self, args)) });
      } catch (e) {}
    };
    after(JSON, 'parse', clean);
    if (window.Response) after(Response.prototype, 'json', (p) => (p && typeof p.then === 'function' ? p.then(clean) : p));
    try {
      let first;
      Object.defineProperty(window, 'ytInitialPlayerResponse', {
        configurable: true,
        get: () => first,
        set: (v) => { first = clean(v); },
      });
    } catch (e) {}
  }

  // YouTube's own ad-blocker checks. The wall ("Ad blockers violate YouTube's Terms
  // of Service") is a player answer: the video comes back as an error, with an
  // "enforcement message" or a link to support.google.com/youtube/answer/3037019.
  // It can already be in the answer that comes with the page. The ideas below come
  // from the YouTube quick fixes of the uBlock Origin filter maintainers
  // (github.com/uBlockOrigin/uAssets, GPL-3.0). This is BrowserCraft's own code,
  // nothing is copied:
  //  1. On the wall the video is loaded again through the player: first as it is
  //     (often enough), then asking the way YouTube plays it on a channel page, where
  //     there are no ads, then two more ways. The way that worked is kept for the tab.
  //     What is left of the wall on the page (the message over a hidden player) goes.
  //  2. YouTube's player reports an "abnormality" when the ads it expected don't
  //     come, and then shows the wall itself. That report is dropped.
  //  3. The 17-second wait YouTube puts before the video for ad-blocker users is cut short.
  if (OPT.prune) {
    const WAYS = [
      null, // the request as it is
      (b) => { b.context.client.clientScreen = 'CHANNEL'; },
      (b) => { b.params = 'oAEBogYBLg'; },
      (b) => { b.params = 'eAFgAQ'; },
    ];
    let way = 0;
    try { way = Math.min(Math.max(0, parseInt(sessionStorage.getItem('bcYTway'), 10) || 0), WAYS.length - 1); } catch (e) {}
    const toStr = Function.prototype.toString;
    const stringify = JSON.stringify;
    // The player request: the one with an attestationRequest, from the website's client.
    const playerRequest = (o) => !!(o && typeof o === 'object' && !Array.isArray(o) && o.attestationRequest
      && o.context && o.context.client && o.context.client.clientName === 'WEB');
    try {
      JSON.stringify = new Proxy(stringify, {
        apply: (f, self, args) => {
          const change = WAYS[way];
          if (change && playerRequest(args[0])) {
            try {
              const b = JSON.parse(Reflect.apply(f, JSON, [args[0]]));
              change(b);
              args = [b].concat(Array.prototype.slice.call(args, 1));
            } catch (e) {}
          }
          return Reflect.apply(f, self, args);
        },
      });
    } catch (e) {}
    YT.wall = (r) => {
      try {
        const s = r && r.playabilityStatus;
        if (!s || s.status === 'OK' || !s.errorScreen) return false;
        const e = s.errorScreen;
        if (e.playerErrorMessageRenderer && e.playerErrorMessageRenderer.playerCaptchaViewModel) return false;
        return !!e.enforcementMessageViewModel || stringify(e).includes('answer/3037019');
      } catch (e) { return false; }
    };
    // The wall on the player: load the video again, each time another way, until
    // every way was tried once for this video.
    let last = null; // { id, way, at, n }: the last reload and how many for this video
    YT.retry = (player, r) => {
      const q = new URLSearchParams(location.search);
      const id = (r.videoDetails && r.videoDetails.videoId) || q.get('v');
      if (!id) return;
      const now = Date.now();
      if (last && last.id === id) {
        if (now - last.at < 3000) return; // the new answer may not be there yet
        if (last.n >= WAYS.length) return; // every way tried: the wall stays
        way = (last.way + 1) % WAYS.length;
        try { sessionStorage.setItem('bcYTway', String(way)); } catch (e) {}
        last = { id, way, at: now, n: last.n + 1 };
      } else {
        last = { id, way, at: now, n: 1 };
      }
      const c = r.playerConfig && r.playerConfig.playbackStartConfig;
      const start = (c && c.startSeconds) || parseInt(q.get('t'), 10) || 0;
      try { player.loadVideoById(id, start); } catch (e) {}
    };
    // The video plays again, but the page still shows the wall's message and keeps
    // the player hidden ("player-unavailable"): both go.
    YT.unhide = () => {
      const page = document.querySelector('ytd-watch-flexy[player-unavailable]');
      const msg = document.querySelector('#error-screen');
      if (!page || !msg || msg.hidden) return;
      if (!msg.querySelector('ytd-enforcement-message-view-model') && !msg.innerHTML.includes('answer/3037019')) return;
      page.removeAttribute('player-unavailable');
      msg.hidden = true;
    };
    // 2. A callback that shows the wall when the player finds the ads missing.
    try {
      const seen = new WeakMap();
      const nop = function () {};
      const bad = (fn) => {
        if (typeof fn !== 'function') return false;
        let b = seen.get(fn);
        if (b === undefined) {
          try { b = toStr.call(fn).includes('onAbnormalityDetected'); } catch (e) { b = false; }
          seen.set(fn, b);
        }
        return b;
      };
      Promise.prototype.then = new Proxy(Promise.prototype.then, {
        apply: (f, self, args) => {
          if (bad(args[0])) args = [nop].concat(Array.prototype.slice.call(args, 1));
          return Reflect.apply(f, self, args);
        },
      });
    } catch (e) {}
    // 3. The wait: a 17-second timer that runs the browser's own (bound) function.
    try {
      window.setTimeout = new Proxy(window.setTimeout, {
        apply: (f, self, args) => {
          if (args[1] === 17000 && typeof args[0] === 'function') {
            try {
              if (toStr.call(args[0]).includes('[native code]')) args = [args[0], 17].concat(Array.prototype.slice.call(args, 2));
            } catch (e) {}
          }
          return Reflect.apply(f, self, args);
        },
      });
    } catch (e) {}
  }

  // Ad slots (hidden with CSS, so YouTube's own layout stays intact).
  const HIDE = [
    '#masthead-ad', '#player-ads', '#panels > ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"]',
    'ytd-ad-slot-renderer', 'ytd-in-feed-ad-layout-renderer', 'ytd-banner-promo-renderer',
    'ytd-promoted-sparkles-web-renderer', 'ytd-promoted-video-renderer', 'ytd-display-ad-renderer',
    'ytd-companion-slot-renderer', 'ytd-action-companion-ad-renderer', 'ytd-player-legacy-desktop-watch-ads-renderer',
    'ytd-statement-banner-renderer', 'ytd-search-pyv-renderer', 'ytm-promoted-sparkles-web-renderer',
    'ytd-rich-item-renderer:has(> #content > ytd-ad-slot-renderer)',
    'ytd-rich-section-renderer:has(ytd-statement-banner-renderer)',
    '.ytp-ad-overlay-container', '.ytp-ad-overlay-slot', '.ytp-featured-product', '.ytd-merch-shelf-renderer',
  ];
  // Settings -> Ad blocker -> Hide YouTube Shorts.
  const SHORTS = [
    'ytd-reel-shelf-renderer', 'ytd-rich-shelf-renderer[is-shorts]', 'ytd-rich-section-renderer:has(ytd-rich-shelf-renderer[is-shorts])',
    'ytd-guide-entry-renderer:has(a[href="/shorts/"])', 'ytd-guide-entry-renderer:has(a[title="Shorts"])',
    'ytd-mini-guide-entry-renderer:has(a[href="/shorts/"])', 'ytd-mini-guide-entry-renderer[aria-label="Shorts"]',
    'ytd-video-renderer:has(a[href^="/shorts/"])', 'ytd-grid-video-renderer:has(a[href^="/shorts/"])',
    'ytd-rich-item-renderer:has(a[href^="/shorts/"])', 'ytm-reel-shelf-renderer', 'ytm-shorts-lockup-view-model',
    'grid-shelf-view-model:has(ytm-shorts-lockup-view-model)',
  ];
  const addCss = () => {
    const root = document.head || document.documentElement;
    if (!root) return false;
    const s = document.createElement('style');
    s.id = 'suppa-yt';
    s.textContent = HIDE.concat(OPT.shorts ? SHORTS : []).map((x) => x + '{display:none!important}').join('\n');
    root.appendChild(s);
    return true;
  };
  if (!addCss()) document.addEventListener('readystatechange', addCss, { once: true });

  // Video ads.
  const SKIP = '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-slot button, '
    + 'button[id^="skip-button"], .ytp-skip-ad button, [class*="skip-ad-button"], [class*="ad-skip-button"], .videoAdUiSkipButton';
  // The Skip button, once it can be pressed (it is there but hidden during the countdown).
  function skipButton(player) {
    for (const b of player.querySelectorAll(SKIP)) {
      const r = b.getBoundingClientRect();
      const cs = getComputedStyle(b);
      if (r.width > 4 && r.height > 4 && cs.visibility !== 'hidden' && cs.display !== 'none' && +cs.opacity > 0.1 && !b.disabled) return b;
    }
    return null;
  }
  function pressSkip(player) {
    const b = skipButton(player);
    if (!b) return;
    try { b.click(); } catch (e) {}
    const r = b.getBoundingClientRect();
    // BrowserCraft clicks the middle of the button like a real mouse (YouTube ignores script clicks).
    try { window.chrome.webview.postMessage('suppa-yt-skip:' + JSON.stringify({ x: r.left + r.width / 2, y: r.top + r.height / 2 })); } catch (e) {}
  }
  let saved = null;   // the viewer's own sound and speed, put back after the ad
  let watched = null; // the player being watched for ads
  function check() {
    const player = document.querySelector('#movie_player, .html5-video-player');
    if (!player) return;
    if (player !== watched) {
      // Only the player's class changes matter (YouTube marks ads with "ad-showing").
      watched = player;
      new MutationObserver(check).observe(player, { attributes: true, attributeFilter: ['class'] });
    }
    const video = player.querySelector('video');
    const ad = player.classList.contains('ad-showing') || player.classList.contains('ad-interrupting');
    if (ad && video) {
      if (saved === null) saved = { muted: video.muted, rate: video.playbackRate > 4 ? 1 : video.playbackRate };
      video.muted = true;
      if (isFinite(video.duration) && video.duration > 0 && video.currentTime < video.duration - 0.1) {
        try { video.currentTime = video.duration; } catch (e) {}
      }
      try { video.playbackRate = 16; } catch (e) {}
      if (video.paused) video.play().catch(() => {});
      pressSkip(player);
    } else if (!ad && saved !== null) {
      if (video) {
        video.muted = saved.muted;
        video.playbackRate = saved.rate;
      }
      saved = null;
    }
  }
  // The player appears later and is replaced on some page changes: look every 0.5 s.
  // (Settings -> Ad blocker -> "Skip YouTube ads" off: only the ad slots are hidden.)
  if (OPT.skip) {
    setInterval(check, 400);
    check();
  }

  // Watch pages, once a second: the wall (load the video again, clear what is left) and an ad
  // stitched into the video stream itself ("SSAP, AD" in the player's stats), jumped over.
  if (YT.wall || OPT.skip) {
    setInterval(() => {
      if (!/^\/(watch|live\/)/.test(location.pathname)) return;
      const player = document.getElementById('movie_player');
      if (!player || typeof player.getPlayerResponse !== 'function') return;
      let r = null;
      try { r = player.getPlayerResponse(); } catch (e) {}
      if (r && YT.wall && YT.wall(r)) { YT.retry(player, r); return; }
      if (r && YT.unhide && r.playabilityStatus && r.playabilityStatus.status === 'OK') YT.unhide();
      if (!OPT.skip) return;
      try {
        const st = player.getStatsForNerds && player.getStatsForNerds();
        const pr = player.getProgressState && player.getProgressState();
        if (st && String(st.debug_info || '').startsWith('SSAP, AD') && pr && pr.duration > 0 && pr.current < pr.duration - 0.5) player.seekTo(pr.duration);
      } catch (e) {}
    }, 1000);
  }
})();
