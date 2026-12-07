//! The {{px}} app in a browser tab: the entry point only. Everything the app does is
//! `{{px}}-app-views` over `{{px}}-app-viewmodels`, the same as the desktop's.
//!
//! Built by `build.sh` (nightly: gpui's web platform needs it) into `dist/`: `index.html` (a
//! loader that checks the browser before anything large is downloaded), `mt/` (the app, threaded)
//! and `engine/` (`{{px}}-engine-web` in kitchen-web's worker script).
//!
//! The page's runtime (docs: Targets): the server that served it (`{{px}} serve --web`, signed in
//! with a pairing code or a kept token), else its own engine worker. Both are kitchen-web
//! `PageLink`s, the same `Runtime` the desktop calls in-process.
#![cfg(target_family = "wasm")]

use std::sync::Arc;

use gpui_kit::component::TitleBar;
use gpui_kit::{App, AppContext as _, TitlebarOptions, WindowOptions};
use {{px}}_app_api::plugin::{self, Plugin};
use {{px}}_app_views::AppRoot;
use {{px}}_session::Document;
use wasm_bindgen::prelude::*;

/// The page's own engine: kitchen-web's worker script, given {{px}}'s engine module.
const ENGINE: &str = "engine/engine-worker.js?module=./{{px}}_engine_web.js";

/// The font the page brings (a browser gives it none).
const FONT: &str = "Adwaita Sans";

unsafe extern "C" {
    /// Runs the static constructors (the `inventory` registrations of GPUI's actions and CubeCL's
    /// IR). Naming it here matters beyond calling it: when no code calls it, the linker wraps
    /// **every** export in a function that runs all constructors first, so each value that
    /// crosses to JavaScript (thousands per frame) paid for them (dsp-kitchen, 2026-11-15: about
    /// half the frame's time in WebAssembly).
    fn __wasm_call_ctors();
}

/// What the page draws with, as the loader in `index.html` chose it after checking the browser
/// (`window.{{px}}Web.drawing`: "webgpu" or "webgl"); WebGPU with a WebGL2 fallback when the page
/// was opened without the loader.
fn backend() -> gpui_kit::web::WebBackendPreference {
    use gpui_kit::web::WebBackendPreference as B;
    let chosen = web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &"{{px}}Web".into()).ok())
        .and_then(|web| js_sys::Reflect::get(&web, &"drawing".into()).ok())
        .and_then(|d| d.as_string());
    match chosen.as_deref() {
        Some("webgpu") => B::WebGpu,
        Some("webgl") => B::WebGl,
        _ => B::Auto,
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    // A panic in a page aborts with "unreachable": say what it was first (the console; the loader
    // shows `window.{{px}}LastPanic`)
    std::panic::set_hook(Box::new(|info| {
        let text = format!("{{px}} panicked: {info}");
        log::error!("{text}");
        if let Some(w) = web_sys::window() {
            let _ = js_sys::Reflect::set(&w, &"{{px}}LastPanic".into(), &text.into());
        }
    }));
    static CONSTRUCTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !CONSTRUCTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        // SAFETY: the linker's own function; called once, before anything reads a registry
        unsafe { __wasm_call_ctors() };
    }
    // {{px}}'s names on the wire (`/{{px}}`, `/{{px}}-serve.json`, `{{px}}-token`), as the runtime's
    {{px}}_core::init();
    kitchen_network::set_service(kitchen_network::Service {
        name: "{{px}}",
        alpn: b"{{px}}-stream/1",
        pair_alpn: b"{{px}}-pair/1",
    });
    gpui_kit::platform::web_init();
    // The plugins of the desktop app, registered before anything opens a file
    plugin::register(vec![Arc::new({{px}}_app_{{domain}}::Plugin) as Arc<dyn Plugin>]);
    let threads = true;
    let platform = std::rc::Rc::new(gpui_kit::web::WebPlatform::new_with_backend(threads, backend()));
    let application = gpui_kit::Application::with_platform(platform);
    application.run(|cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("AdwaitaSans-Regular.ttf").as_slice())])
            .expect("the font");
        gpui_kit::init(cx);
        // The Design System's look (the same as the desktop's), then the page's font
        kitchen_ui::theme::use_look(kitchen_ui::theme::Look::new(kitchen_ui::theme::Palette::COBALT), cx);
        gpui_kit::component::Theme::global_mut(cx).font_family = FONT.into();
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions { title: Some("{{project-name}}".into()), ..TitleBar::title_bar_options() }),
            ..Default::default()
        };
        let window = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| AppRoot::new(Document::new("untitled"), None, window, cx))
        })
        .expect("the browser window");
        log::info!("{{px}}-app: window open");
        // The runtime: the server that served the page, else the page's own engine worker
        let root = window.update(cx, |root, _, _| root.workbench().downgrade()).expect("the window");
        cx.spawn(async move |cx| {
            let link = match kitchen_web::page::serve_info().await {
                // Signed in with the link's code or a kept token; asks for nothing else here (a
                // project adds kitchen's sign-in form: lucem's web/src/lib.rs)
                Ok(Some(info)) => kitchen_web::sign_in::sign_in(&info, true, Box::new(|_| Box::pin(async { None }))).await,
                Ok(None) => kitchen_web::page::start_worker(ENGINE).await.map(|(link, _)| link),
                Err(e) => Err(e),
            };
            match link {
                Ok(link) => {
                    let _ = root.update(cx, |w, cx| w.set_runtime(Some(link), cx));
                }
                Err(e) => log::error!("{{px}}-app: no runtime: {e}"),
            }
        })
        .detach();
    });
}
