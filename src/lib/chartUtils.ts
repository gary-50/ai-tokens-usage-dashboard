import type { Chart, ChartType, TooltipModel } from "chart.js";
import { parseYmd, ymdLocal } from "./format";

export type DynamicDailyEntry = Record<string, number | string> & { date: string };

export function filterByDays<T extends { date: string }>(
  data: T[],
  range: string,
): T[] {
  if (range === "all" || !range) return data;
  const days = parseInt(range, 10);
  if (!Number.isFinite(days) || days <= 0) return data;
  const cutoff = new Date();
  cutoff.setDate(cutoff.getDate() - days);
  const cutoffStr = ymdLocal(cutoff);
  return data.filter((d) => d.date >= cutoffStr);
}

export function filterDateKeysByRange(
  dates: string[],
  range: string,
): string[] {
  if (range === "all" || !range) return dates;
  const days = parseInt(range, 10);
  if (!Number.isFinite(days) || days <= 0) return dates;
  const cutoff = new Date();
  cutoff.setDate(cutoff.getDate() - days);
  const cutoffStr = ymdLocal(cutoff);
  return dates.filter((date) => date >= cutoffStr);
}

function getEntryNumber(
  entry: Record<string, number | string>,
  key: string,
): number {
  const value = entry[key];
  return typeof value === "number" && Number.isFinite(value)
    ? value
    : Number(value) || 0;
}

export function sumDailyEntriesByKeys(
  entries: DynamicDailyEntry[],
  keys: string[],
): Record<string, number> {
  const totals: Record<string, number> = {};

  for (const entry of entries) {
    if (!entry.date) continue;
    totals[entry.date] = keys.reduce(
      (sum, key) => sum + getEntryNumber(entry, key),
      0,
    );
  }

  return totals;
}

export function costDailyEntriesByKeys(
  entries: DynamicDailyEntry[],
  keys: string[],
  rates: Record<string, number>,
): Record<string, number> {
  const totals: Record<string, number> = {};

  for (const entry of entries) {
    if (!entry.date) continue;
    totals[entry.date] = keys.reduce((sum, key) => {
      const tokens = getEntryNumber(entry, key);
      const rate = rates[key] || 0;
      return sum + tokens * rate;
    }, 0);
  }

  return totals;
}

export function aggregateDailyValuesByMonth(
  dailyValues: Record<string, number>,
): Record<string, number> {
  const totals: Record<string, number> = {};

  for (const [date, value] of Object.entries(dailyValues)) {
    const month = date.slice(0, 7);
    if (!month) continue;
    totals[month] = (totals[month] || 0) + value;
  }

  return totals;
}

export function aggregateDailyValuesByWeek(
  dailyValues: Record<string, number>,
): Record<string, number> {
  const totals: Record<string, number> = {};

  for (const [date, value] of Object.entries(dailyValues)) {
    const parsed = parseYmd(date);
    if (!parsed) continue;

    const weekStart = new Date(parsed);
    weekStart.setDate(parsed.getDate() - parsed.getDay());
    const weekKey = ymdLocal(weekStart);
    totals[weekKey] = (totals[weekKey] || 0) + value;
  }

  return totals;
}

export function getSortedMetricKeys(
  ...maps: Array<Record<string, number>>
): string[] {
  return [...new Set(maps.flatMap((map) => Object.keys(map)))].sort();
}

function getThemeValue(variable: string, fallback: string): string {
  if (typeof document === "undefined") return fallback;
  return getComputedStyle(document.documentElement).getPropertyValue(variable).trim() || fallback;
}

export function getThemeGridColor(isDark: boolean): string {
  return getThemeValue(
    "--chart-grid",
    isDark ? "rgba(255,255,255,0.06)" : "rgba(0,0,0,0.08)",
  );
}

export function getTextColor(isDark: boolean): string {
  return getThemeValue(
    "--text-secondary",
    isDark ? "rgba(255,255,255,0.7)" : "rgba(30,30,30,0.8)",
  );
}

export function getCrosshairColor(isDark: boolean): string {
  return getThemeValue(
    "--crosshair-color",
    isDark ? "rgba(168,85,247,0.25)" : "rgba(168,85,247,0.2)",
  );
}

export function getHoverBandColor(isDark: boolean): string {
  return getThemeValue(
    "--chart-hover-band",
    isDark ? "rgba(255,255,255,0.045)" : "rgba(99,102,241,0.08)",
  );
}

function escapeHtml(value: unknown): string {
  return String(value)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function getOrCreateTooltipEl(): HTMLDivElement | null {
  if (typeof document === "undefined") return null;

  let tooltipEl = document.getElementById("chartjs-html-tooltip") as HTMLDivElement | null;
  if (!tooltipEl) {
    tooltipEl = document.createElement("div");
    tooltipEl.id = "chartjs-html-tooltip";
    tooltipEl.className = "chartjs-html-tooltip";
    document.body.appendChild(tooltipEl);
  }

  return tooltipEl;
}

export function hideHtmlTooltip(): void {
  const tooltipEl = typeof document === "undefined"
    ? null
    : document.getElementById("chartjs-html-tooltip");
  tooltipEl?.classList.remove("visible");
}

type ExternalTooltipContext = {
  chart: Chart<ChartType>;
  tooltip: TooltipModel<ChartType>;
};

export function renderExternalTooltip(context: ExternalTooltipContext): void {
  const tooltipEl = getOrCreateTooltipEl();
  if (!tooltipEl) return;

  const { chart, tooltip } = context;
  if (!tooltip || tooltip.opacity === 0 || !tooltip.body?.length) {
    tooltipEl.classList.remove("visible");
    return;
  }

  const titleHtml = (tooltip.title ?? [])
    .map((line) => `<div class="tooltip-title-line">${escapeHtml(line)}</div>`)
    .join("");

  const bodyHtml = (tooltip.body ?? [])
    .map((bodyItem, index) => {
      const color = tooltip.labelColors?.[index];
      const swatchStyle = [
        color?.backgroundColor ? `background:${color.backgroundColor}` : "",
        color?.borderColor ? `border-color:${color.borderColor}` : "",
      ]
        .filter(Boolean)
        .join(";");

      const lines = (bodyItem.lines ?? [])
        .map((line) => `<div class="tooltip-line">${escapeHtml(line)}</div>`)
        .join("");

      return `
        <div class="tooltip-row">
          <span class="tooltip-swatch" style="${swatchStyle}"></span>
          <div class="tooltip-copy">${lines}</div>
        </div>
      `;
    })
    .join("");

  const beforeBodyHtml = (tooltip.beforeBody ?? []).length > 0
    ? `<div class="tooltip-extra tooltip-extra-before">${(tooltip.beforeBody ?? [])
      .map((line) => `<div>${escapeHtml(line)}</div>`)
      .join("")}</div>`
    : "";

  const afterBodyHtml = (tooltip.afterBody ?? []).length > 0
    ? `<div class="tooltip-extra tooltip-extra-after">${(tooltip.afterBody ?? [])
      .map((line) => `<div>${escapeHtml(line)}</div>`)
      .join("")}</div>`
    : "";

  const footerHtml = (tooltip.footer ?? []).length > 0
    ? `<div class="tooltip-footer">${(tooltip.footer ?? [])
      .map((line) => `<div>${escapeHtml(line)}</div>`)
      .join("")}</div>`
    : "";

  const tooltipMarkup = `
    <div class="tooltip-title">${titleHtml}</div>
    <div class="tooltip-body">${bodyHtml}</div>
    ${beforeBodyHtml}
    ${afterBodyHtml}
    ${footerHtml}
  `;
  if (tooltipEl.dataset.markup !== tooltipMarkup) {
    tooltipEl.innerHTML = tooltipMarkup;
    tooltipEl.dataset.markup = tooltipMarkup;
  }

  const canvasRect = chart.canvas.getBoundingClientRect();
  let left = window.pageXOffset + canvasRect.left + tooltip.caretX;
  let top = window.pageYOffset + canvasRect.top + tooltip.caretY;

  tooltipEl.style.left = `${left}px`;
  tooltipEl.style.top = `${top}px`;
  tooltipEl.classList.add("visible");

  const width = tooltipEl.offsetWidth;
  const height = tooltipEl.offsetHeight;
  const minLeft = window.pageXOffset + 12 + width / 2;
  const maxLeft = window.pageXOffset + document.documentElement.clientWidth - 12 - width / 2;
  left = Math.min(Math.max(left, minLeft), maxLeft);

  let finalTop = top - height - 14;
  const minTop = window.pageYOffset + 12;
  const maxTop = window.pageYOffset + window.innerHeight - 12 - height;
  if (finalTop < minTop) {
    finalTop = Math.min(top + 18, maxTop);
  }

  tooltipEl.style.left = `${left}px`;
  tooltipEl.style.top = `${finalTop}px`;
}

export function getTooltipStyle(isDark: boolean) {
  return {
    enabled: false as const,
    mode: "index" as const,
    intersect: false,
    animation: false as const,
    position: "nearest" as const,
    external: renderExternalTooltip,
    backgroundColor: getThemeValue(
      "--tooltip-bg",
      isDark ? "rgba(15,15,30,0.95)" : "rgba(255,255,255,0.95)",
    ),
    titleColor: getThemeValue("--tooltip-title", isDark ? "#fff" : "#1e1e1e"),
    bodyColor: getThemeValue(
      "--tooltip-text",
      isDark ? "rgba(255,255,255,0.8)" : "rgba(30,30,30,0.8)",
    ),
    borderColor: getThemeValue(
      "--tooltip-border",
      isDark ? "rgba(255,255,255,0.1)" : "rgba(0,0,0,0.1)",
    ),
    borderWidth: 1,
    cornerRadius: 10,
    padding: 12,
    titleFont: { weight: "bold" as const, size: 13 },
    bodyFont: { size: 12 },
    bodySpacing: 6,
    boxPadding: 6,
    caretSize: 8,
    displayColors: true,
    boxWidth: 12,
    boxHeight: 12,
    filter: (item: { raw: unknown }, _index: number, items: Array<{ raw: unknown }>) => {
      const raw = item.raw;
      if (raw === undefined || raw === null) return false;
      if (typeof raw === "number" && Number.isNaN(raw)) return false;
      if (raw !== 0) return true;

      if (!Array.isArray(items) || items.length <= 1) return true;
      return !items.some((entry) => entry.raw !== undefined && entry.raw !== null && entry.raw !== 0);
    },
  };
}
