# Performance and resource budgets

## Objective
Keep the desktop responsive on Raspberry Pi 1. Optimize from measurements, not assumptions.

## Measurements
- Boot to usable graphical session.
- Shell and application cold-start time.
- Idle and peak RSS for shell and apps.
- Total available memory under representative workload.
- Idle and redraw CPU use.
- SD-card I/O and excessive logging.
- Responsiveness during move, resize, and expose events.

## Measurement rules
Record device, OS, kernel, display mode, release, workload, and method. Repeat timing measurements. Distinguish RSS from VSZ; VSZ is not physical RAM consumption. Compare only similar workloads and display settings.

## Optimization order
1. Remove unnecessary background work and polling.
2. Avoid full-window redraws when partial redraw is possible.
3. Bound image decoding and caches.
4. Reuse buffers and rasterized glyphs.
5. Minimize dependencies and loaded resources.
6. Avoid compositing and decorative effects unless measurements justify them.

## Budgets
No hard per-process or whole-desktop RAM budget is set yet. Establish initial budgets after collecting baseline measurements on the actual Raspberry Pi 1 and record their rationale here.