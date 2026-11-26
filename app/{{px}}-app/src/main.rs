//! The {{px}} desktop app: the workbench (view `{{px}}-views` over view-model `{{px}}-viewmodels`)
//! with the plugins it is built with.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use gpui_kit::component::TitleBar;
use gpui_kit::{App, AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use {{px}}_viewmodels::plugin::{self, AppPlugin};
use {{px}}_views::{PanelPlugin, WorkbenchView, register_panels};
use {{px}}_session::Document;

#[derive(Parser, Debug)]
#[command(name = "{{px}}-app", version, about = "{{description}}")]
struct Args {
    /// A session to open (.json); without it, a new one
    session: Option<PathBuf>,
}

/// The plugins this build has (features).
fn register_plugins() {
    #[allow(unused_mut)]
    let mut plugins: Vec<Arc<dyn AppPlugin>> = Vec::new();
    #[allow(unused_mut)]
    let mut panels: Vec<Arc<dyn PanelPlugin>> = Vec::new();
    #[cfg(feature = "{{domain}}")]
    {
        plugins.push(Arc::new({{px}}_app_{{domain}}::Plugin));
        panels.push(Arc::new({{px}}_app_{{domain}}::Plugin));
    }
    plugin::register(plugins);
    register_panels(panels);
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    {{px}}_model::init();
    register_plugins();
    let args = Args::parse();
    let document = match &args.session {
        Some(path) => {{px}}_session::open(path)?,
        None => Document::new("untitled"),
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
        gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| WorkbenchView::new(document, window, cx)))
            .expect("failed to open the main window");
        cx.activate(true);
    });
    Ok(())
}
