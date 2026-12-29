(function () {
  if (document.getElementById('pycentric-legal-bar')) return;
  var CFG = {"appName": "pummel_web", "license": "Apache-2.0", "popiaTier": "popia-exempt", "gaStatus": "Clear for GA", "dataProcessed": ["Public, synthetic, or strictly local on-device data only; zero server-side PII collection.", "First-party consent cookie (pycentric_consent_v1) storing your opt-in/opt-out decision.", "Optional browser-local UI preferences (theme, Calm Mode, filters) when permitted."], "openPoints": [], "disclaimer": "Information and tools provided by this application are for operational and educational use only and do not constitute legal, financial, or professional advice."};
  var COOKIE = 'pycentric_consent_v1';
  var MAX_AGE = 15552000;

  function readConsent() {
    try {
      var parts = document.cookie ? document.cookie.split('; ') : [];
      for (var i = 0; i < parts.length; i++) {
        if (parts[i].indexOf(COOKIE + '=') === 0) {
          var v = JSON.parse(decodeURIComponent(parts[i].slice(COOKIE.length + 1)));
          if (v && typeof v.preferences === 'boolean' && typeof v.analytics === 'boolean') return v;
        }
      }
    } catch (e) {}
    return null;
  }

  function saveConsent(prefs, analytics) {
    var next = { version: 1, necessary: true, preferences: !!prefs, analytics: !!analytics, decidedAt: new Date().toISOString() };
    try {
      document.cookie = COOKIE + '=' + encodeURIComponent(JSON.stringify(next)) + '; SameSite=Lax; Path=/; Max-Age=' + MAX_AGE;
      localStorage.setItem(COOKIE, JSON.stringify(next));
      window.__PYCENTRIC_CONSENT__ = next;
      window.dispatchEvent(new CustomEvent('pycentric:consent-changed', { detail: next }));
    } catch (e) {}
    return next;
  }

  function isDark() {
    try {
      if (document.documentElement.classList.contains('dark')) return true;
      var t = document.documentElement.getAttribute('data-theme');
      if (t === 'dark') return true;
      if (t === 'light') return false;
      return window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
    } catch (e) { return false; }
  }

  function hasBuiltBy() {
    try {
      var els = document.querySelectorAll('footer, a, p, span, div');
      for (var i = 0; i < els.length; i++) {
        var el = els[i];
        if (el.id === 'pycentric-legal-bar' || el.id === 'pycentric-legal-dialog' || el.id === 'pycentric-cookie-banner') continue;
        if (el.children.length <= 2 && /built by pycentric/i.test((el.textContent || '').trim())) {
          var r = el.getBoundingClientRect();
          if (r.width > 0 && r.height > 0) return true;
        }
      }
    } catch (e) {}
    return false;
  }

  function injectCss() {
    if (document.getElementById('pycentric-legal-css')) return;
    var s = document.createElement('style');
    s.id = 'pycentric-legal-css';
    s.textContent = [
      '#pycentric-legal-dialog:modal{overscroll-behavior:contain;width:min(760px,94vw);max-height:86vh;margin:auto;border-radius:16px;padding:0;border:1px solid rgba(148,163,184,0.35);box-shadow:0 24px 60px rgba(0,0,0,0.42);font-family:system-ui,-apple-system,sans-serif;font-size:13px;line-height:1.5;overflow:hidden;}',
      '#pycentric-legal-dialog[open]{display:flex;flex-direction:column;}',
      '#pycentric-legal-dialog::backdrop{overflow:hidden;overscroll-behavior:contain;background:rgba(2,6,23,0.62);backdrop-filter:blur(2px);}',
      '#pycentric-legal-dialog button{font-family:inherit;cursor:pointer;}',
      '.pyc-btn{padding:6px 12px;border-radius:8px;font-size:12px;font-weight:600;border:1px solid rgba(148,163,184,0.4);background:transparent;color:inherit;}',
      '.pyc-btn-primary{background:#0d9488;color:#fff;border-color:#0d9488;}',
      '.pyc-tab{padding:8px 12px;font-size:12px;font-weight:600;background:transparent;border:none;border-bottom:2px solid transparent;color:inherit;opacity:0.7;}',
      '.pyc-tab[aria-pressed="true"]{border-bottom-color:#0d9488;opacity:1;}'
    ].join('');
    document.head.appendChild(s);
  }

  function esc(str) {
    return String(str || '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  function mount() {
    if (document.getElementById('pycentric-legal-bar')) return;
    injectCss();
    var consent = readConsent();
    if (consent) window.__PYCENTRIC_CONSENT__ = consent;
    var activeTab = 'cookies';
    var alreadyHasBrand = hasBuiltBy();

    var dlg = document.createElement('dialog');
    dlg.id = 'pycentric-legal-dialog';
    dlg.setAttribute('closedby', 'any');
    dlg.setAttribute('data-testid', 'pycentric-legal-dialog');
    dlg.setAttribute('aria-labelledby', 'pycentric-legal-dialog-title');

    var banner = null;

    function paintTheme() {
      var dark = isDark();
      dlg.style.background = dark ? '#0f172a' : '#ffffff';
      dlg.style.color = dark ? '#e2e8f0' : '#0f172a';
      bar.style.background = dark ? 'rgba(15,23,42,0.82)' : 'rgba(255,255,255,0.88)';
      bar.style.color = dark ? '#e2e8f0' : '#1e293b';
      bar.style.borderColor = dark ? 'rgba(255,255,255,0.16)' : 'rgba(15,23,42,0.14)';
      if (banner) {
        banner.style.background = dark ? 'rgba(15,23,42,0.96)' : 'rgba(255,255,255,0.96)';
        banner.style.color = dark ? '#e2e8f0' : '#0f172a';
        banner.style.borderColor = dark ? 'rgba(255,255,255,0.18)' : 'rgba(15,23,42,0.16)';
      }
    }

    function renderDialog() {
      var c = readConsent();
      var prefsVal = c ? c.preferences : true;
      var analyticsVal = c ? c.analytics : false;
      var openPtsHtml = '';
      if (CFG.openPoints && CFG.openPoints.length) {
        openPtsHtml = '<div style="border:1px solid rgba(217,119,6,0.45);background:rgba(245,158,11,0.1);border-radius:10px;padding:10px 12px;margin-top:10px;">' +
          '<strong style="display:block;margin-bottom:4px;">Open Legal / GA Points (' + esc(CFG.gaStatus) + ')</strong>' +
          '<ul style="margin:0;padding-left:18px;font-size:12px;">' +
          CFG.openPoints.map(function (pt) { return '<li>' + esc(pt) + '</li>'; }).join('') +
          '</ul></div>';
      }
      var dataList = CFG.dataProcessed.map(function (d) { return '<li>' + esc(d) + '</li>'; }).join('');
      var body = '';
      if (activeTab === 'cookies') {
        body = '<p style="margin-top:0;">Manage first-party browser cookies for <strong>' + esc(CFG.appName) + '</strong>. No third-party advertising cookies or cross-site trackers are loaded.</p>' +
          '<div style="display:grid;gap:8px;">' +
          '<div style="border:1px solid rgba(148,163,184,0.3);border-radius:10px;padding:10px;"><strong>Strictly Necessary (pycentric_consent_v1)</strong><div style="font-size:12px;opacity:0.78;">Stores your cookie choice (SameSite=Lax, 180 days). Always active.</div></div>' +
          '<label style="display:flex;justify-content:space-between;gap:12px;border:1px solid rgba(148,163,184,0.3);border-radius:10px;padding:10px;cursor:pointer;"><span><strong>UI Preferences</strong><span style="display:block;font-size:12px;opacity:0.78;">Theme, Calm Mode, and local filters.</span></span><input id="pyc-pref-chk" type="checkbox"' + (prefsVal ? ' checked' : '') + '></label>' +
          '<label style="display:flex;justify-content:space-between;gap:12px;border:1px solid rgba(148,163,184,0.3);border-radius:10px;padding:10px;cursor:pointer;"><span><strong>Optional First-Party Telemetry</strong><span style="display:block;font-size:12px;opacity:0.78;">Off by default. Non-PII aggregate diagnostics only.</span></span><input id="pyc-ana-chk" type="checkbox"' + (analyticsVal ? ' checked' : '') + '></label>' +
          '</div>' +
          '<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-top:14px;">' +
          '<span style="font-size:11px;opacity:0.75;font-family:monospace;">' + (c ? 'Saved: prefs=' + (c.preferences ? 'on' : 'off') + ', analytics=' + (c.analytics ? 'on' : 'off') : 'No choice saved yet') + '</span>' +
          '<div style="display:flex;gap:8px;"><button type="button" class="pyc-btn" id="pyc-dlg-reject">Reject Optional (Opt Out)</button><button type="button" class="pyc-btn pyc-btn-primary" id="pyc-dlg-save">Save Preferences</button></div></div>';
      } else if (activeTab === 'privacy') {
        body = '<p style="margin-top:0;">Privacy Policy for <strong>' + esc(CFG.appName) + '</strong> operated by <strong>PyCentric (Pty) Ltd</strong> (Republic of South Africa) under the <strong>Protection of Personal Information Act 4 of 2013 (POPIA)</strong> and <strong>PAIA Act 2 of 2000</strong>.</p>' +
          '<p><strong>GA Status:</strong> ' + esc(CFG.gaStatus) + ' · <strong>POPIA Tier:</strong> ' + esc(CFG.popiaTier) + '</p>' +
          '<strong>1. Data Actually Processed</strong><ul style="margin:6px 0 10px;padding-left:18px;">' + dataList + '</ul>' +
          '<strong>2. POPIA Rights &amp; Regulator</strong><p style="margin:4px 0 8px;">Under POPIA Sections 11 and 23-25 you may request access, correction, or deletion of personal information and withdraw consent at any time. Complaints: Information Regulator South Africa (inforegulator.org.za, POPIAComplaints@inforegulator.org.za).</p>' +
          '<strong>3. Security &amp; Breach Notice</strong><p style="margin:4px 0;">Security safeguards follow POPIA Section 19. Verified compromises trigger notification under POPIA Section 22.</p>' +
          openPtsHtml;
      } else {
        body = '<p style="margin-top:0;">Terms of Use for <strong>' + esc(CFG.appName) + '</strong> (' + esc(CFG.license) + ') provided by <strong>PyCentric (Pty) Ltd</strong> under South African law.</p>' +
          '<strong>1. License &amp; Copyright</strong><p style="margin:4px 0 8px;">Governed by ' + esc(CFG.license) + ' and the South African Copyright Act 98 of 1978.</p>' +
          '<strong>2. ECTA &amp; Consumer Protection</strong><p style="margin:4px 0 8px;">Electronic agreements operate under ECTA Act 25 of 2002. Nothing limits statutory consumer rights or excludes liability for gross negligence under CPA Act 68 of 2008 Section 51(1)(c).</p>' +
          '<strong>3. Acceptable Use</strong><p style="margin:4px 0 8px;">Unauthorised access or interference is prohibited under the Cybercrimes Act 19 of 2020.</p>' +
          '<strong>4. Disclaimer &amp; Jurisdiction</strong><p style="margin:4px 0 8px;">' + esc(CFG.disclaimer) + '</p>' +
          '<p style="margin:4px 0;">Jurisdiction: High Court of South Africa, Western Cape Division, Cape Town.</p>';
      }

      dlg.innerHTML =
        '<div style="padding:14px 18px;border-bottom:1px solid rgba(148,163,184,0.28);display:flex;justify-content:space-between;align-items:center;gap:12px;">' +
        '<div><h1 id="pycentric-legal-dialog-title" style="margin:0;font-size:15px;font-weight:700;">' + esc(CFG.appName) + ' - Legal, Privacy &amp; Cookies</h1>' +
        '<div style="font-size:11px;opacity:0.7;">POPIA Act 4 of 2013 · PAIA · ECTA · CPA · Cybercrimes Act</div></div>' +
        '<button type="button" class="pyc-btn" id="pyc-dlg-close" aria-label="Close legal dialog">Close</button></div>' +
        '<div style="padding:0 14px;border-bottom:1px solid rgba(148,163,184,0.25);display:flex;gap:4px;flex-wrap:wrap;">' +
        '<button type="button" class="pyc-tab" data-tab="cookies" aria-pressed="' + (activeTab === 'cookies') + '">Cookies &amp; Opt-Out</button>' +
        '<button type="button" class="pyc-tab" data-tab="privacy" aria-pressed="' + (activeTab === 'privacy') + '">Privacy Policy</button>' +
        '<button type="button" class="pyc-tab" data-tab="terms" aria-pressed="' + (activeTab === 'terms') + '">Terms of Use</button></div>' +
        '<div style="padding:16px 18px;overflow-y:auto;flex:1;">' + body + '</div>' +
        '<div style="padding:10px 18px;border-top:1px solid rgba(148,163,184,0.25);display:flex;justify-content:space-between;align-items:center;font-size:11px;opacity:0.8;">' +
        '<a href="https://pycentric.co.za" target="_blank" rel="noopener noreferrer" style="color:inherit;font-weight:600;text-decoration:underline;">Built by PyCentric</a>' +
        '<span>Republic of South Africa</span></div>';

      var tabs = dlg.querySelectorAll('.pyc-tab');
      for (var t = 0; t < tabs.length; t++) {
        tabs[t].addEventListener('click', function (ev) {
          activeTab = ev.currentTarget.getAttribute('data-tab');
          renderDialog();
        });
      }
      var closeBtn = dlg.querySelector('#pyc-dlg-close');
      if (closeBtn) closeBtn.addEventListener('click', function () { dlg.close(); });
      var rejBtn = dlg.querySelector('#pyc-dlg-reject');
      if (rejBtn) rejBtn.addEventListener('click', function () { saveConsent(false, false); hideBanner(); dlg.close(); });
      var saveBtn = dlg.querySelector('#pyc-dlg-save');
      if (saveBtn) saveBtn.addEventListener('click', function () {
        var pc = dlg.querySelector('#pyc-pref-chk');
        var ac = dlg.querySelector('#pyc-ana-chk');
        saveConsent(pc ? pc.checked : true, ac ? ac.checked : false);
        hideBanner();
        dlg.close();
      });
    }

    function openLegal(tab) {
      activeTab = tab;
      renderDialog();
      paintTheme();
      if (!dlg.open) dlg.showModal();
    }

    function hideBanner() {
      if (banner && banner.parentNode) banner.parentNode.removeChild(banner);
      banner = null;
    }

    dlg.addEventListener('close', function () { dlg.returnValue = ''; });
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      var pressedOutside = false;
      function outside(e) {
        var r = dlg.getBoundingClientRect();
        return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      }
      dlg.addEventListener('pointerdown', function (e) { pressedOutside = dlg.open && outside(e); });
      dlg.addEventListener('pointerup', function (e) { if (pressedOutside && dlg.open && outside(e)) dlg.close(); pressedOutside = false; });
    }

    var bar = document.createElement('footer');
    bar.id = 'pycentric-legal-bar';
    if (!alreadyHasBrand) bar.setAttribute('data-testid', 'pycentric-brand-footer');
    bar.setAttribute('role', 'contentinfo');
    bar.setAttribute('style', 'position:fixed;right:10px;bottom:8px;z-index:45;display:inline-flex;align-items:center;gap:8px;padding:4px 10px;border-radius:9999px;border:1px solid;backdrop-filter:blur(8px);font-family:system-ui,-apple-system,sans-serif;font-size:11px;line-height:1;box-shadow:0 2px 8px rgba(15,23,42,0.12);');

    function mkLink(label, testid, fn) {
      var b = document.createElement('button');
      b.type = 'button';
      b.textContent = label;
      b.setAttribute('data-testid', testid);
      b.setAttribute('style', 'background:none;border:none;padding:0;margin:0;color:inherit;font:inherit;opacity:0.85;cursor:pointer;text-decoration:underline;text-underline-offset:2px;');
      b.addEventListener('click', fn);
      return b;
    }

    bar.appendChild(mkLink('Privacy', 'footer-privacy-btn', function () { openLegal('privacy'); }));
    bar.appendChild(mkLink('Terms', 'footer-terms-btn', function () { openLegal('terms'); }));
    bar.appendChild(mkLink('Cookies', 'footer-cookies-btn', function () { openLegal('cookies'); }));
    if (!alreadyHasBrand) {
      var a = document.createElement('a');
      a.href = 'https://pycentric.co.za';
      a.target = '_blank';
      a.rel = 'noopener noreferrer';
      a.textContent = 'Built by PyCentric';
      a.setAttribute('style', 'color:inherit;font-weight:700;text-decoration:none;');
      bar.appendChild(a);
    }

    if (!consent) {
      banner = document.createElement('aside');
      banner.id = 'pycentric-cookie-banner';
      banner.setAttribute('data-testid', 'pycentric-cookie-banner');
      banner.setAttribute('aria-label', 'Cookie and privacy choices');
      banner.setAttribute('style', 'position:fixed;left:12px;bottom:40px;z-index:46;max-width:520px;border-radius:14px;border:1px solid;padding:12px 14px;font-family:system-ui,-apple-system,sans-serif;font-size:12px;line-height:1.4;box-shadow:0 12px 32px rgba(15,23,42,0.22);backdrop-filter:blur(10px);');
      banner.innerHTML =
        '<div style="font-weight:700;margin-bottom:4px;">Cookies &amp; Privacy (POPIA Act 4 of 2013)</div>' +
        '<div style="opacity:0.85;margin-bottom:10px;">' + esc(CFG.appName) + ' uses first-party storage (<code>pycentric_consent_v1</code>). Optional analytics are off by default with zero ad trackers.</div>' +
        '<div style="display:flex;flex-wrap:wrap;gap:6px;">' +
        '<button type="button" class="pyc-btn" id="pyc-bn-cfg" data-testid="cookie-settings-btn">Settings</button>' +
        '<button type="button" class="pyc-btn" id="pyc-bn-rej" data-testid="cookie-reject-btn">Reject Optional</button>' +
        '<button type="button" class="pyc-btn pyc-btn-primary" id="pyc-bn-acc" data-testid="cookie-accept-btn">Accept All</button></div>';
      banner.querySelector('#pyc-bn-cfg').addEventListener('click', function () { openLegal('cookies'); });
      banner.querySelector('#pyc-bn-rej').addEventListener('click', function () { saveConsent(false, false); hideBanner(); });
      banner.querySelector('#pyc-bn-acc').addEventListener('click', function () { saveConsent(true, true); hideBanner(); });
      document.body.appendChild(banner);
    }

    document.body.appendChild(bar);
    document.body.appendChild(dlg);
    paintTheme();
    try {
      var obs = new MutationObserver(paintTheme);
      obs.observe(document.documentElement, { attributes: true, attributeFilter: ['class', 'data-theme'] });
    } catch (e) {}
  }

  function sched() { window.setTimeout(mount, 700); }
  if (document.readyState === 'complete') sched();
  else window.addEventListener('load', sched, { once: true });
})();
