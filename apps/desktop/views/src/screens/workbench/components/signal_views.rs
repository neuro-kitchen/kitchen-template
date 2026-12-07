//! The session's signal in kitchen's views: a time panel of its channels, and a histogram of the
//! values in the visible window (a plot bound to the clock), on one clock and one selection.

use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::component::h_flex;
use gpui_kit::{AnyElement, App, AppContext as _, Entity, IntoElement, ParentElement as _, Styled as _, div, px};
use kitchen_plot::charts::{Group, stat};
use kitchen_plot::{ChartGrid, Ink};
use kitchen_scene::Selection;
use kitchen_time::{ClockState, TimeBinding, TimeMode};
use kitchen_views::time_panel::{Lane, MemoryTraces, TraceLane};
use kitchen_views::{Clock, PlotView, SelectionModel, TimePanel};
use {{px}}_app_viewmodels::screens::workbench::SignalData;

/// Bins of the histogram.
const BINS: usize = 40;

pub struct SignalViews {
    pub panel: Entity<TimePanel>,
    pub plot: Entity<PlotView>,
}

impl SignalViews {
    pub fn new(signal: SignalData, cx: &mut App) -> Self {
        let clock = cx.new(|_| Clock::new());
        let selection = cx.new(|_| SelectionModel::new());
        let signal = Arc::new(signal);
        let traces = Arc::new(MemoryTraces {
            samples: signal.samples.clone(),
            channels: signal.channels,
            rate: signal.rate,
            start: 0.0,
            unit: String::new(),
        });
        let (c, s, title) = (clock.clone(), selection.clone(), signal.name.clone());
        let panel = cx.new(|cx| {
            let mut p = TimePanel::new(c, s, cx);
            p.add_lane(title, Lane::Trace(TraceLane::new(traces)), cx);
            p
        });
        // The values of channel 0 in the visible window
        let binding = TimeBinding::on_reference(TimeMode::Visible);
        let (sig, b) = (signal.clone(), binding.clone());
        let build = Rc::new(move |clock: &ClockState, _: &Selection| {
            let n = sig.len();
            let at = |t: f64| ((t * sig.rate).max(0.0) as usize).min(n);
            let shown = kitchen_plot::time::range_of(&b, clock).map_or(0..n, |r| at(r.start)..at(r.end).max(at(r.start)));
            let values = sig.channel(0)[shown].iter().map(|&v| v as f64).collect();
            stat::histogram(&[Group::new("values", Ink::Series(0), values)], BINS, None, "value").map(ChartGrid::one)
        });
        let plot = cx.new(|cx| PlotView::new(build, binding, None, clock.clone(), selection, cx));
        Self { panel, plot }
    }

    /// The time panel beside the histogram.
    pub fn element(&self) -> AnyElement {
        h_flex()
            .h(px(320.))
            .flex_none()
            .gap(px(4.))
            .child(div().flex_1().h_full().min_w_0().child(self.panel.clone()))
            .child(div().w(px(360.)).h_full().child(self.plot.clone()))
            .into_any_element()
    }
}
