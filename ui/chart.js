/* Time-series charts.
 *
 * Deliberately plain: a 2px line over a 10%-opacity wash, hairline gridlines
 * that stay out of the way, and a crosshair with a tooltip because an HTML
 * chart that cannot be interrogated is a picture, not an instrument.
 *
 * One rule enforced structurally: every series in a chart shares one y-axis.
 * Two scales stacked in one frame can be made to show any relationship you
 * like, which is why they are never used here.
 */

import { axisGutter, segmentByGaps } from "./lib.js";

// The left gutter is sized per chart from the labels it will actually draw: a
// fixed width clipped "195.3 MB/s" down to "95.3", and the axis then read as
// non-monotonic, which is worse than no axis at all.
const PAD = { top: 10, right: 12, bottom: 20, left: 58 };

/** Rounds an axis maximum up to a clean 1 / 2 / 5 × 10ⁿ step. */
export function niceTicks(max, count = 4) {
  if (!(max > 0)) return { max: 1, step: 1 };
  const rough = max / count;
  const mag = 10 ** Math.floor(Math.log10(rough));
  const norm = rough / mag;
  const step = (norm <= 1 ? 1 : norm <= 2 ? 2 : norm <= 5 ? 5 : 10) * mag;
  // Rounded to the step's own precision: without this a 0.42 maximum comes
  // back as 0.6000000000000001, which then leaks into label text and into the
  // accumulating tick loop.
  const top = Number((Math.ceil(max / step) * step).toPrecision(12));
  return { max: top, step };
}

export function timeLabel(t, span) {
  const d = new Date(t * 1000);
  const pad = (n) => String(n).padStart(2, "0");
  // Below two days, the clock is what matters; beyond it, the date is.
  if (span <= 48 * 3600) return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
  // The month is spelled out: 5/1 is two different days depending on the reader.
  return d.toLocaleDateString("en-GB", { day: "numeric", month: "short" });
}

/** A single moment: the clock alone while that is unambiguous, else with its day. */
export function momentLabel(t, span) {
  const clock = timeLabel(t, 0);
  return span <= 86400 ? clock : `${timeLabel(t, Infinity)} ${clock}`;
}

/**
 * host: element to draw into.
 * opts: { series: [{name, color, points: [[t, v], …]}], yFormat, yMin, yMax,
 *         yUnit, height, empty }
 * yUnit: size of the larger unit yFormat switches to, so that gridlines land on
 *        round numbers of what is printed rather than of what is stored.
 */
export function drawChart(host, opts) {
  const { series = [], yFormat = String, height = 150, empty = "No history yet" } = opts;
  const width = host.clientWidth;
  if (width < 40) return;

  const all = series.flatMap((s) => s.points);
  if (all.length < 2) {
    host.innerHTML = `<div class="chart-empty">${empty}</div>`;
    return;
  }

  const t0 = Math.min(...all.map((p) => p[0]));
  const t1 = Math.max(...all.map((p) => p[0]));
  const span = Math.max(1, t1 - t0);
  const peak = Math.max(...all.map((p) => p[1]), opts.yMin ?? 0);
  // An explicit ceiling is a real quantity — installed memory, 100% — and must
  // be used exactly. Rounding it up the way an automatic axis is rounded puts
  // a 31 GB machine on a 40 GB scale and wastes a quarter of the frame.
  const unit = opts.yUnit && peak >= opts.yUnit ? opts.yUnit : 1;
  const nice = niceTicks((opts.yMax ?? peak) / unit);
  const step = nice.step * unit;
  const yMax = opts.yMax ?? nice.max * unit;

  // Work out every label first, so the gutter can be sized to fit them.
  const ticks = [];
  for (let v = 0; v <= yMax + 1e-9; v += step) {
    if (v > yMax) break;
    ticks.push(v);
  }
  const left = axisGutter(ticks.map((v) => yFormat(v, yMax)));

  const w = width - left - PAD.right;
  const h = height - PAD.top - PAD.bottom;
  const x = (t) => left + ((t - t0) / span) * w;
  const y = (v) => PAD.top + h - (Math.min(v, yMax) / yMax) * h;

  const parts = [];

  // Gridlines and y labels first, so every mark sits above them.
  for (const v of ticks) {
    const gy = y(v).toFixed(1);
    parts.push(
      `<line class="grid" x1="${left}" y1="${gy}" x2="${left + w}" y2="${gy}"/>`,
      `<text class="tick" x="${left - 8}" y="${gy}" text-anchor="end" dominant-baseline="middle">${yFormat(v, yMax)}</text>`,
    );
  }

  // X labels at the ends and the middle — enough to orient, few enough to read.
  for (const frac of [0, 0.5, 1]) {
    const t = t0 + span * frac;
    parts.push(
      `<text class="tick" x="${x(t).toFixed(1)}" y="${height - 6}" text-anchor="${
        frac === 0 ? "start" : frac === 1 ? "end" : "middle"
      }">${timeLabel(t, span)}</text>`,
    );
  }

  const base = (PAD.top + h).toFixed(1);
  for (const s of series) {
    const usable = s.points.filter((p) => Number.isFinite(p[1]));
    // Drawn as one path per unbroken run. Joining across a stretch with no
    // samples would assert the value moved smoothly through it, which is how
    // a machine that was switched off overnight came to show a steady climb.
    for (const run of segmentByGaps(usable)) {
      if (run.length < 2) continue;
      const d = run
        .map((p, i) => `${i ? "L" : "M"}${x(p[0]).toFixed(1)},${y(p[1]).toFixed(1)}`)
        .join(" ");
      // The wash is a fill under the line, never a saturated block.
      parts.push(
        `<path d="${d} L${x(run.at(-1)[0]).toFixed(1)},${base} L${x(run[0][0]).toFixed(1)},${base} Z" fill="${s.color}" opacity="0.10"/>`,
        `<path d="${d}" fill="none" stroke="${s.color}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>`,
      );
    }
  }

  // Annotations last, so they sit above every line.
  drawMarkers(parts, opts.markers ?? [], { x, y, w, yMax, left });

  parts.push(
    `<line class="crosshair" x1="0" y1="${PAD.top}" x2="0" y2="${PAD.top + h}" opacity="0"/>`,
  );

  host.innerHTML =
    `<svg class="chart-svg" width="${width}" height="${height}" role="img">${parts.join("")}</svg>`;

  attachHover(host, { series, x, y, t0, t1, width, height, yFormat, left });
}

/* Points out the handful of moments worth pointing at, and names them where
   there is room. Labels are placed only when they fit and do not collide —
   a label that overlaps its neighbour is worse than no label, and the list
   beneath the chart carries every one of them regardless. */
function drawMarkers(parts, markers, { x, y, w, yMax, left }) {
  let lastLabelEnd = -Infinity;
  for (const m of markers) {
    const cx = x(m.t);
    const cy = y(Math.min(m.v, yMax));
    // A 2px ring in the surface colour keeps the dot legible where it sits on
    // top of the line it belongs to.
    parts.push(
      `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="4.5" fill="${m.color}" stroke="var(--surface)" stroke-width="2"/>`,
    );
    if (!m.label) continue;

    const width = m.label.length * 6 + 10;
    const start = cx - width / 2;
    if (start < lastLabelEnd + 6 || start < left || start + width > left + w) continue;
    lastLabelEnd = start + width;

    const ty = Math.max(PAD.top + 9, cy - 10);
    parts.push(
      `<text class="marker-label" x="${cx.toFixed(1)}" y="${ty.toFixed(1)}" text-anchor="middle">${escapeXml(m.label)}</text>`,
    );
  }
}

function escapeXml(s) {
  return String(s).replace(/[&<>"']/g, (c) =>
    ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&apos;" })[c]);
}

/* Crosshair and readout. The hit area is the whole plot, not the 2px line —
   asking someone to hover a hairline is asking them not to bother. */
function attachHover(host, ctx) {
  const svg = host.querySelector(".chart-svg");
  const cross = host.querySelector(".crosshair");
  const tip = document.getElementById("tip");
  if (!svg || !tip) return;

  svg.addEventListener("mousemove", (ev) => {
    const box = svg.getBoundingClientRect();
    const px = ev.clientX - box.left;
    const frac = (px - ctx.left) / (ctx.width - ctx.left - PAD.right);
    const t = ctx.t0 + Math.max(0, Math.min(1, frac)) * (ctx.t1 - ctx.t0);

    cross.setAttribute("x1", ctx.x(t).toFixed(1));
    cross.setAttribute("x2", ctx.x(t).toFixed(1));
    cross.setAttribute("opacity", "1");

    const rows = ctx.series
      .map((s) => {
        const near = nearest(s.points, t);
        if (!near) return "";
        return `<div class="tip-row"><span class="tip-key" style="background:${s.color}"></span>${s.name} — ${ctx.yFormat(near[1], near[1])}</div>`;
      })
      .join("");

    const when = new Date(t * 1000);
    tip.innerHTML = `<div class="tip-title">${when.toLocaleString()}</div>${rows}`;
    tip.dataset.show = "true";

    const r = tip.getBoundingClientRect();
    let left = ev.clientX + 14;
    if (left + r.width > window.innerWidth - 8) left = ev.clientX - r.width - 14;
    tip.style.left = `${Math.max(8, left)}px`;

    // Prefer above the plot, but drop below when there is no room — sitting it
    // over the controls above the chart is worse than either.
    const above = box.top - r.height - 8;
    tip.style.top = `${above >= 8 ? above : Math.min(window.innerHeight - r.height - 8, box.bottom + 8)}px`;
  });

  svg.addEventListener("mouseleave", () => {
    cross.setAttribute("opacity", "0");
    tip.dataset.show = "false";
  });
}

function nearest(points, t) {
  let best = null;
  let bestGap = Infinity;
  for (const p of points) {
    const gap = Math.abs(p[0] - t);
    if (gap < bestGap) {
      bestGap = gap;
      best = p;
    }
  }
  return best;
}

/** A bare trend line with no axes, for sitting inside a row or a panel. */
export function drawSparkline(host, points, color, height = 34) {
  const width = host.clientWidth;
  if (width < 20 || points.length < 2) {
    host.innerHTML = "";
    return;
  }
  const t0 = points[0][0];
  const t1 = points.at(-1)[0];
  const span = Math.max(1, t1 - t0);
  const peak = Math.max(...points.map((p) => p[1]), 1);
  const x = (t) => ((t - t0) / span) * width;
  const y = (v) => height - 2 - (v / peak) * (height - 4);
  // One line per unbroken run, for the same reason as the full charts: nothing
  // is known about the hours in between.
  const paths = segmentByGaps(points).filter((run) => run.length > 1).map((run) => {
    const d = run.map((p, i) => `${i ? "L" : "M"}${x(p[0]).toFixed(1)},${y(p[1]).toFixed(1)}`).join(" ");
    return `<path d="${d} L${x(run.at(-1)[0]).toFixed(1)},${height} L${x(run[0][0]).toFixed(1)},${height} Z" fill="${color}" opacity="0.10"/>` +
      `<path d="${d}" fill="none" stroke="${color}" stroke-width="2" stroke-linejoin="round" vector-effect="non-scaling-stroke"/>`;
  });
  // Stretches with its panel, whose width follows the window.
  host.innerHTML = `<svg width="100%" height="${height}" viewBox="0 0 ${width} ${height}" preserveAspectRatio="none">
    ${paths.join("")}
  </svg>`;
}
