use crate::config::GameConfig;

/// Script injetado na inicialização de cada jogo para:
/// 1) Limitar FPS de requestAnimationFrame no Modo Eco (reduz GPU/CPU/RAM de buffers)
/// 2) Pausar animações CSS pesadas quando habilitado
/// 3) Opcionalmente manter `document.hidden = false` para jogos idle não pararem em 2º plano
pub fn build_init_script(game: &GameConfig) -> String {
    let eco = game.eco_mode;
    let fps = game.eco_fps.clamp(1, 60);
    let pause_anim = game.pause_animations;
    let keep_alive = game.keep_alive_spoof;

    format!(
        r#"(function() {{
  if (window.__IDLEDOCK__) return;

  const state = {{
    ecoMode: {eco},
    ecoFps: {fps},
    pauseAnimations: {pause_anim},
    keepAliveSpoof: {keep_alive},
  }};

  const origRAF = window.requestAnimationFrame.bind(window);
  const origCancelRAF = window.cancelAnimationFrame.bind(window);
  let nextHandle = 1;
  const timers = new Map();
  let lastFrameTs = 0;

  window.requestAnimationFrame = function(cb) {{
    if (!state.ecoMode || state.ecoFps >= 60) {{
      return origRAF(cb);
    }}
    const handle = nextHandle++;
    const interval = Math.max(16, Math.floor(1000 / Math.max(1, state.ecoFps)));
    const now = performance.now();
    const delay = Math.max(0, interval - (now - lastFrameTs));

    const tid = window.setTimeout(function() {{
      timers.delete(handle);
      lastFrameTs = performance.now();
      try {{
        cb(lastFrameTs);
      }} catch (err) {{
        console.error('[IdleDock rAF]', err);
      }}
    }}, delay);

    timers.set(handle, tid);
    return handle;
  }};

  window.cancelAnimationFrame = function(handle) {{
    if (timers.has(handle)) {{
      window.clearTimeout(timers.get(handle));
      timers.delete(handle);
      return;
    }}
    return origCancelRAF(handle);
  }};

  // Keep-Alive: impede jogos idle de pausarem quando ocultos ou na bandeja
  try {{
    const origHiddenDesc = Object.getOwnPropertyDescriptor(Document.prototype, 'hidden');
    const origVisDesc = Object.getOwnPropertyDescriptor(Document.prototype, 'visibilityState');

    Object.defineProperty(Document.prototype, 'hidden', {{
      configurable: true,
      get: function() {{
        if (state.keepAliveSpoof) return false;
        return origHiddenDesc && origHiddenDesc.get ? origHiddenDesc.get.call(this) : false;
      }}
    }});

    Object.defineProperty(Document.prototype, 'visibilityState', {{
      configurable: true,
      get: function() {{
        if (state.keepAliveSpoof) return 'visible';
        return origVisDesc && origVisDesc.get ? origVisDesc.get.call(this) : 'visible';
      }}
    }});

    document.addEventListener('visibilitychange', function(e) {{
      if (state.keepAliveSpoof) {{
        e.stopImmediatePropagation();
      }}
    }}, true);
  }} catch (_) {{}}

  const STYLE_ID = '__idledock_eco_style__';
  function syncEcoCss() {{
    const shouldPause = state.ecoMode && state.pauseAnimations;
    let el = document.getElementById(STYLE_ID);
    if (shouldPause) {{
      if (!el) {{
        el = document.createElement('style');
        el.id = STYLE_ID;
        el.textContent = `
          *, *::before, *::after {{
            animation-play-state: paused !important;
            transition-duration: 0.001ms !important;
            scroll-behavior: auto !important;
          }}
        `;
        (document.head || document.documentElement).appendChild(el);
      }}
    }} else if (el) {{
      el.remove();
    }}
  }}

  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', syncEcoCss, {{ once: true }});
  }} else {{
    syncEcoCss();
  }}

  window.__IDLEDOCK__ = {{
    apply: function(next) {{
      if (typeof next.ecoMode === 'boolean') state.ecoMode = next.ecoMode;
      if (typeof next.ecoFps === 'number') state.ecoFps = Math.max(1, Math.min(60, next.ecoFps));
      if (typeof next.pauseAnimations === 'boolean') state.pauseAnimations = next.pauseAnimations;
      if (typeof next.keepAliveSpoof === 'boolean') state.keepAliveSpoof = next.keepAliveSpoof;
      syncEcoCss();
    }},
    getState: function() {{ return Object.assign({{}}, state); }}
  }};
}})();"#
    )
}

pub fn build_update_script(game: &GameConfig) -> String {
    build_custom_update_script(
        game.eco_mode,
        game.eco_fps,
        game.pause_animations,
        game.keep_alive_spoof,
    )
}

pub fn build_custom_update_script(
    eco_mode: bool,
    eco_fps: u32,
    pause_animations: bool,
    keep_alive_spoof: bool,
) -> String {
    format!(
        "window.__IDLEDOCK__ && window.__IDLEDOCK__.apply({{ ecoMode: {}, ecoFps: {}, pauseAnimations: {}, keepAliveSpoof: {} }});",
        eco_mode,
        eco_fps.clamp(1, 60),
        pause_animations,
        keep_alive_spoof
    )
}

/// Gera script seguro para preencher automaticamente e-mail e senha salvos em formulários
/// React/Vue/HTML (incluindo SigmaProject), com trava 1-shot para não entrar em loop.
pub fn build_autofill_script(
    email: &str,
    password: &str,
    auto_submit: bool,
    force_now: bool,
) -> String {
    if email.is_empty() && password.is_empty() {
        return String::new();
    }
    let email_json = serde_json::to_string(email).unwrap_or_else(|_| "\"\"".into());
    let pass_json = serde_json::to_string(password).unwrap_or_else(|_| "\"\"".into());

    format!(
        r#"(function() {{
  const EMAIL = {email_json};
  const PASS = {pass_json};
  const AUTO_SUBMIT = {auto_submit};
  const FORCE_NOW = {force_now};

  function setNativeValue(el, val) {{
    if (!el || !val) return false;
    const proto = Object.getPrototypeOf(el);
    const desc = Object.getOwnPropertyDescriptor(proto, 'value')
      || Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value');
    if (desc && desc.set) {{
      desc.set.call(el, val);
    }} else {{
      el.value = val;
    }}
    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
    return true;
  }}

  function isVisible(el) {{
    if (!el) return false;
    const st = window.getComputedStyle(el);
    return st && st.display !== 'none' && st.visibility !== 'hidden' && el.offsetParent !== null;
  }}

  function findInputs() {{
    const passInputs = Array.from(document.querySelectorAll('input[type="password"]')).filter(isVisible);
    const passEl = passInputs[0] || null;
    if (!passEl) return {{ emailEl: null, passEl: null }};

    const form = passEl.closest('form') || document;
    const candidates = Array.from(
      form.querySelectorAll('input[type="email"], input[type="text"], input:not([type])')
    ).filter(isVisible);

    let emailEl = candidates.find(el =>
      (el.type && el.type.toLowerCase() === 'email') ||
      /mail|user|login|conta/i.test((el.name || '') + ' ' + (el.id || '') + ' ' + (el.placeholder || ''))
    ) || candidates[0] || null;

    return {{ emailEl, passEl }};
  }}

  function findSubmitButton(passEl) {{
    const form = passEl.closest('form') || document;
    const submitBtn = form.querySelector('button[type="submit"], input[type="submit"]');
    if (submitBtn && isVisible(submitBtn)) return submitBtn;
    const btns = Array.from(form.querySelectorAll('button')).filter(isVisible);
    return btns.find(b => /entrar|login|acessar|sign in|log in/i.test(b.textContent || '')) || null;
  }}

  function tryFill() {{
    if (!FORCE_NOW && window.__IDLEDOCK_AUTOFILL_DONE__) return true;
    const {{ emailEl, passEl }} = findInputs();
    if (!passEl) return false;

    let filled = false;
    if (emailEl && EMAIL && (FORCE_NOW || !emailEl.value)) {{
      setNativeValue(emailEl, EMAIL);
      filled = true;
    }}
    if (passEl && PASS && (FORCE_NOW || !passEl.value)) {{
      setNativeValue(passEl, PASS);
      filled = true;
    }}

    if (filled) {{
      window.__IDLEDOCK_AUTOFILL_DONE__ = true;
      if (AUTO_SUBMIT) {{
        setTimeout(() => {{
          const btn = findSubmitButton(passEl);
          if (btn && !btn.disabled) btn.click();
        }}, 250);
      }}
      return true;
    }}
    return false;
  }}

  if (FORCE_NOW) {{
    tryFill();
    return;
  }}

  // Para telas SPA (ex: SigmaProject), observa montagem do formulário por até 15s
  let attempts = 0;
  function poll() {{
    if (tryFill() || attempts++ > 30) return;
    setTimeout(poll, 500);
  }}
  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', poll, {{ once: true }});
  }} else {{
    poll();
  }}
}})();"#
    )
}
