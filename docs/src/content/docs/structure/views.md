---
title: Views
description: "How {{px}} shows data: kitchen's clock, selection, time panel and charts, from the workbench up."
sidebar:
  order: 9
---

{{px}} draws its data with kitchen's views, so it looks and behaves like every app in the family:
one **clock** per workspace (a cursor and a visible window in seconds), one **selection**, and
views that follow both.

The workbench shows the session's first source this way
(`apps/desktop/views/src/screens/workbench/components/signal_views.rs`):

| View | Crate | Shows |
|---|---|---|
| `TimePanel` | kitchen-views | a trace lane per source: its channels, auto-scaled, every peak kept at any zoom |
| `PlotView` | kitchen-views + kitchen-plot | a histogram of the values in the visible window: a chart bound to time (`TimeMode::Visible`) |

The wheel zooms time, a drag moves it, a click seeks; the histogram follows the window.

## Adding a view

- **A chart:** build it with `kitchen_plot::charts` (histogram, KDE, ECDF, box, violin, scatter,
  hexbin, contour, raster, PSTH, trajectory, place map…) from the clock's state and the
  selection, and give the builder to a `PlotView` with the `TimeBinding` it follows.
- **A lane:** implement `TraceSource` (or `SpectrogramSource`) over your data and add a
  `Lane` to the panel. For long recordings, read through `kitchen-scene-store`'s pyramids instead
  of loading the data (the workbench reads at most 16 M values).
- **Frames:** a `FrameView` over a video or an `ImageStack`, with keypoint, ROI or mask layers.

Every chart and view is described in kitchen's guide:
[Views and plots](https://neuro-kitchen.github.io/kitchen/views/overview/).
