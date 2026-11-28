// Suppa Browser - interface font and text size (Settings -> Appearance).
// Used by the bar, menus, Settings, History and Downloads: every font size in
// the page's style sheets is multiplied by the text size, and the chosen font
// replaces Segoe UI. Web pages keep their own fonts.
//   SuppaText.apply('Arial', 110)
(function () {
  if (window.SuppaText) return;
  let cur = '';
  function scaleRules(rules, f) {
    for (const r of rules) {
      if (r.cssRules) scaleRules(r.cssRules, f);          // @media etc.
      if (!r.style) continue;
      if (r._suppaFs === undefined) r._suppaFs = r.style.fontSize || '';
      const fs = r._suppaFs;
      const m = /^([\d.]+)(px|pt)$/.exec(fs);
      if (!m) continue;
      const v = f === 1 ? fs : (Math.round(parseFloat(m[1]) * f * 100) / 100) + m[2];
      if (r.style.fontSize !== v) r.style.fontSize = v;
    }
  }
  window.SuppaText = {
    apply(font, size) {
      const f = Math.min(1.6, Math.max(0.6, (+size || 100) / 100));
      const key = (font || '') + '|' + f;
      if (key === cur) return;
      cur = key;
      for (const sh of document.styleSheets) {
        try { scaleRules(sh.cssRules, f); } catch (e) {}
      }
      let st = document.getElementById('suppa-text');
      if (!st) {
        st = document.createElement('style');
        st.id = 'suppa-text';
        (document.head || document.documentElement).appendChild(st);
      }
      const fam = font ? '"' + String(font).replace(/["\\]/g, '') + '", ' : '';
      st.textContent = font ? 'body, button, input, select, textarea { font-family: ' + fam + '"Segoe UI", system-ui, sans-serif !important; }'
        + ' code, .pw-pass, #cpop .codes input { font-family: Consolas, monospace !important; }' : '';
    },
  };
})();
