//! The {{px}} desktop app: the views (`{{px}}-app-views`) in a window, on the runtime of the
//! session's folder (`{{px}}-app-runtime`), with the plugins this build has.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use gpui_kit::component::TitleBar;
use gpui_kit::{App, AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use {{px}}_app_api::plugin::{self, Plugin};
use {{px}}_app_views::AppRoot;
use {{px}}_session::Document;

#[derive(Parser, Debug)]
#[command(name = "{{px}}-app", version, about = "{{description}}")]
struct Args {
    /// A session to open (.json); without it, a new one in the current folder
    session: Option<PathBuf>,
}

/// The plugins this build has (features).
fn register_plugins() {
    #[allow(unused_mut)]
    let mut plugins: Vec<Arc<dyn Plugin>> = Vec::new();
    #[cfg(feature = "{{domain}}")]
    plugins.push(Arc::new({{px}}_app_{{domain}}::Plugin));
    plugin::register(plugins);
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    // {{px}}'s names on the wire and the compute layer's prefix: first, before anything else
    {{px}}_runtime::init();
    register_plugins();
    let args = Args::parse();
    let (document, folder) = match &args.session {
        Some(path) => ({{px}}_session::open(path)?, path.parent().map_or_else(|| PathBuf::from("."), PathBuf::from)),
        None => (Document::new("untitled"), std::env::current_dir()?),
    };
    // The runtime of the session's folder; without one the app still opens (and says why)
    let runtime = match {{px}}_app_runtime::project_runtime(&folder) {
        Ok(rt) => Some(rt),
        Err(why) => {
            tracing::warn!("no runtime for {}: {why}", folder.display());
            None
        }
    };

    gpui_kit::application().run(move |cx: &mut App| {
        gpui_kit::init(cx);
        // The Design System's look. Cobalt is kitchen's own accent: give the project its own
        // (`Palette::from_rgb`, or one of kitchen-ui's palettes)
        kitchen_ui::theme::use_look(kitchen_ui::theme::Look::new(kitchen_ui::theme::Palette::COBALT), cx);
        // One main window: closing it ends the app (Linux / Windows convention)
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions { title: Some("{{project-name}}".into()), ..TitleBar::title_bar_options() }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1200.), px(800.)), cx))),
            window_min_size: Some(size(px(640.), px(480.))),
            app_id: Some("org.neuro-kitchen.{{px}}-app".into()),
            ..TitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| AppRoot::new(document, runtime, window, cx)))
            .expect("failed to open the main window");
        cx.activate(true);
    });
    Ok(())
}
