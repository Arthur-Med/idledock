use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tauri::Webview;

/// Domínios comuns de anúncios, trackers e telemetria bloqueados para poupar RAM e banda.
const AD_TRACKER_PATTERNS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adservice.google.",
    "pagead2.googlesyndication",
    "adnxs.com",
    "adsrvr.org",
    "amazon-adsystem.com",
    "taboola.com",
    "outbrain.com",
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "exoclick.com",
    "mc.yandex.ru",
    "connect.facebook.net",
    "facebook.com/tr",
    "hotjar.com",
    "clarity.ms",
    "sentry.io/api",
    "newrelic.com",
    "criteo.com",
    "rubiconproject.com",
    "pubmatic.com",
    "openx.net",
    "scorecardresearch.com",
    "quantserve.com",
    "moatads.com",
    "mgid.com",
    "revcontent.com",
    "zedo.com",
];

fn is_ad_or_tracker(uri_lower: &str) -> bool {
    AD_TRACKER_PATTERNS.iter().any(|pat| uri_lower.contains(pat))
}

#[cfg(windows)]
pub fn set_muted(webview: &Webview, muted: bool) {
    let _ = webview.with_webview(move |platform_wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
        use windows_core::Interface;

        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(wv8) = core.cast::<ICoreWebView2_8>() {
                let _ = wv8.SetIsMuted(muted);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn set_muted(_webview: &Webview, _muted: bool) {}

#[cfg(windows)]
pub fn set_low_memory_target(webview: &Webview, low: bool) {
    let _ = webview.with_webview(move |platform_wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        };
        use windows_core::Interface;

        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(wv19) = core.cast::<ICoreWebView2_19>() {
                let level = if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                let _ = wv19.SetMemoryUsageTargetLevel(level);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn set_low_memory_target(_webview: &Webview, _low: bool) {}

#[cfg(windows)]
pub fn suspend_webview(webview: &Webview) {
    let _ = webview.hide();
    let _ = webview.with_webview(move |platform_wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use webview2_com::TrySuspendCompletedHandler;
        use windows_core::Interface;

        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(wv3) = core.cast::<ICoreWebView2_3>() {
                let handler = TrySuspendCompletedHandler::create(Box::new(|_res, _ok| Ok(())));
                let _ = wv3.TrySuspend(&handler);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn suspend_webview(webview: &Webview) {
    let _ = webview.hide();
}

#[cfg(windows)]
pub fn resume_webview(webview: &Webview) {
    let _ = webview.with_webview(move |platform_wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use windows_core::Interface;

        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(wv3) = core.cast::<ICoreWebView2_3>() {
                let _ = wv3.Resume();
            }
        }
    });
}

#[cfg(not(windows))]
pub fn resume_webview(_webview: &Webview) {}

#[cfg(windows)]
pub fn reload_webview(webview: &Webview) {
    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            let _ = core.Reload();
        }
    });
}

#[cfg(not(windows))]
pub fn reload_webview(webview: &Webview) {
    let _ = webview.eval("window.location.reload()");
}

/// Ativa salvamento nativo de senhas e preenchimento automático no perfil WebView2 do jogo.
#[cfg(windows)]
pub fn enable_login_persistence(webview: &Webview) {
    let _ = webview.with_webview(move |platform_wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings4;
        use windows_core::Interface;

        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(settings) = core.Settings() {
                if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
                    let _ = s4.SetIsPasswordAutosaveEnabled(true);
                    let _ = s4.SetIsGeneralAutofillEnabled(true);
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn enable_login_persistence(_webview: &Webview) {}

/// Limpa cookies/localStorage/sessão APENAS do perfil deste jogo (não afeta outros jogos ou contas!).
#[cfg(windows)]
pub fn clear_profile_session(webview: &Webview) {
    let _ = webview.with_webview(move |platform_wv| unsafe {
        use webview2_com::ClearBrowsingDataCompletedHandler;
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Profile2, ICoreWebView2_13,
        };
        use windows_core::Interface;

        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(wv13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = wv13.Profile() {
                    if let Ok(p2) = profile.cast::<ICoreWebView2Profile2>() {
                        let handler = ClearBrowsingDataCompletedHandler::create(Box::new(|_| Ok(())));
                        let _ = p2.ClearBrowsingDataAll(&handler);
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn clear_profile_session(_webview: &Webview) {}

/// Instala o interceptor de rede nativo no WebView2 para bloquear ads/trackers e mídia pesada.
#[cfg(windows)]
pub fn attach_network_blocker(
    webview: &Webview,
    ad_block: Arc<AtomicBool>,
    block_media: Arc<AtomicBool>,
    blocked_counter: Arc<AtomicU64>,
) {
    let _ = webview.with_webview(move |platform_wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_2, COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA,
        };
        use webview2_com::{take_pwstr, WebResourceRequestedEventHandler};
        use windows_core::{w, Interface, PWSTR};

        let controller = platform_wv.controller();
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };
        let Ok(wv2) = core.cast::<ICoreWebView2_2>() else {
            return;
        };
        let Ok(env) = wv2.Environment() else {
            return;
        };

        let _ = core.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);

        let handler = WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| {
            let Some(args) = args else {
                return Ok(());
            };

            let do_ads = ad_block.load(Ordering::Relaxed);
            let do_media = block_media.load(Ordering::Relaxed);
            if !do_ads && !do_media {
                return Ok(());
            }

            let mut should_block = false;

            if do_media {
                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT(0);
                if args.ResourceContext(&mut ctx).is_ok()
                    && ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA
                {
                    should_block = true;
                }
            }

            if !should_block && do_ads {
                if let Ok(req) = args.Request() {
                    let mut uri_ptr = PWSTR::null();
                    if req.Uri(&mut uri_ptr).is_ok() {
                        let uri = take_pwstr(uri_ptr).to_ascii_lowercase();
                        if is_ad_or_tracker(&uri) {
                            should_block = true;
                        }
                    }
                }
            }

            if should_block {
                if let Ok(resp) = env.CreateWebResourceResponse(None, 204, w!("No Content"), w!("")) {
                    let _ = args.SetResponse(&resp);
                    blocked_counter.fetch_add(1, Ordering::Relaxed);
                }
            }

            Ok(())
        }));

        let mut token: i64 = 0;
        let _ = core.add_WebResourceRequested(&handler, &mut token);
    });
}

#[cfg(not(windows))]
pub fn attach_network_blocker(
    _webview: &Webview,
    _ad_block: Arc<AtomicBool>,
    _block_media: Arc<AtomicBool>,
    _blocked_counter: Arc<AtomicU64>,
) {
}
