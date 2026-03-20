import {
  Chart,
  CategoryScale,
  LinearScale,
  RadialLinearScale,
  BarElement,
  LineElement,
  PointElement,
  ArcElement,
  Filler,
  Legend,
  Tooltip,
  Title,
  BarController,
  LineController,
  DoughnutController,
  RadarController,
} from "chart.js";
import {
  getCrosshairColor,
  getHoverBandColor,
  renderExternalTooltip,
} from "./chartUtils";

let chartDefaultsInitialized = false;

function getActiveXRegion(chart: Chart) {
  if (chart.options.indexAxis === "y" || !chart.scales.x || !chart.scales.y) {
    return null;
  }

  const activeElements = chart.tooltip?.getActiveElements?.() ?? [];
  if (activeElements.length === 0) {
    return null;
  }

  const [{ index, element }] = activeElements;
  const xScale = chart.scales.x;
  const yScale = chart.scales.y;
  const centerFromScale = Number.isFinite(index)
    ? xScale.getPixelForValue(index)
    : NaN;
  const centerX = Number.isFinite(centerFromScale)
    ? centerFromScale
    : (Number.isFinite(element.x) ? element.x : NaN);

  if (!Number.isFinite(centerX)) {
    return null;
  }

  const leftBoundary = Number.isFinite(index)
    ? xScale.getPixelForValue(index - 0.5)
    : NaN;
  const rightBoundary = Number.isFinite(index)
    ? xScale.getPixelForValue(index + 0.5)
    : NaN;
  const left = Math.max(
    xScale.left,
    Number.isFinite(leftBoundary) ? leftBoundary : centerX,
  );
  const right = Math.min(
    xScale.right,
    Number.isFinite(rightBoundary) ? rightBoundary : centerX,
  );

  return {
    centerX,
    left,
    right,
    top: yScale.top,
    bottom: yScale.bottom,
  };
}

const hoverBandPlugin = {
  id: "hover-band",
  beforeDatasetsDraw(chart: Chart) {
    const region = getActiveXRegion(chart);
    if (!region) {
      return;
    }

    const isDark = document.documentElement.getAttribute("data-theme") !== "light";
    const ctx = chart.ctx;

    ctx.save();
    ctx.fillStyle = getHoverBandColor(isDark);
    ctx.fillRect(
      region.left,
      region.top,
      Math.max(0, region.right - region.left),
      region.bottom - region.top,
    );
    ctx.restore();
  },
};

const crosshairPlugin = {
  id: "crosshair",
  afterDraw(chart: Chart) {
    const region = getActiveXRegion(chart);
    if (!region) {
      return;
    }

    const ctx = chart.ctx;
    const isDark = document.documentElement.getAttribute("data-theme") !== "light";

    ctx.save();
    ctx.beginPath();
    ctx.moveTo(region.centerX, region.top);
    ctx.lineTo(region.centerX, region.bottom);
    ctx.lineWidth = 1;
    ctx.strokeStyle = getCrosshairColor(isDark);
    ctx.setLineDash([4, 4]);
    ctx.stroke();
    ctx.restore();
  },
};

export function initChartDefaults() {
  if (chartDefaultsInitialized) return;

  Chart.register(
    CategoryScale,
    LinearScale,
    RadialLinearScale,
    BarElement,
    LineElement,
    PointElement,
    ArcElement,
    Filler,
    Legend,
    Tooltip,
    Title,
    BarController,
    LineController,
    DoughnutController,
    RadarController,
    hoverBandPlugin,
    crosshairPlugin,
  );
  chartDefaultsInitialized = true;

  Chart.defaults.font.family = "'Inter', 'SF Pro', system-ui, sans-serif";
  Chart.defaults.plugins.legend.labels.usePointStyle = true;
  Chart.defaults.plugins.legend.labels.pointStyle = "circle";
  Chart.defaults.interaction.mode = "index";
  Chart.defaults.interaction.axis = "x";
  Chart.defaults.interaction.intersect = false;
  Chart.defaults.interaction.includeInvisible = true;
  Chart.defaults.hover.mode = "index";
  Chart.defaults.hover.axis = "x";
  Chart.defaults.hover.intersect = false;
  Chart.defaults.transitions.active.animation.duration = 0;
  Chart.defaults.animation = {
    duration: 900,
    easing: "easeOutQuart",
  };
  Chart.defaults.elements.bar.borderRadius = 3;
  Chart.defaults.elements.bar.hoverBorderWidth = 2;
  Chart.defaults.elements.arc.hoverOffset = 8;
  Chart.defaults.elements.point.hitRadius = 18;
  Chart.defaults.elements.point.hoverRadius = 5;
  Chart.defaults.plugins.tooltip.enabled = false;
  Chart.defaults.plugins.tooltip.animation = false;
  Chart.defaults.plugins.tooltip.mode = "index";
  Chart.defaults.plugins.tooltip.intersect = false;
  Chart.defaults.plugins.tooltip.position = "nearest";
  Chart.defaults.plugins.tooltip.external = renderExternalTooltip;
  Chart.defaults.plugins.tooltip.cornerRadius = 10;
  Chart.defaults.plugins.tooltip.padding = 12;
  Chart.defaults.plugins.tooltip.bodySpacing = 6;
  Chart.defaults.plugins.tooltip.boxPadding = 6;
  Chart.defaults.plugins.tooltip.caretSize = 8;
  Chart.defaults.plugins.tooltip.displayColors = true;
  Chart.defaults.plugins.tooltip.boxWidth = 12;
  Chart.defaults.plugins.tooltip.boxHeight = 12;

  // Set initial theme
  const isDark = document.documentElement.getAttribute("data-theme") !== "light";
  updateChartTheme(isDark);
}

export function updateChartTheme(isDark: boolean) {
  Chart.defaults.color = isDark ? "rgba(255,255,255,0.7)" : "rgba(30,30,30,0.8)";
  Chart.defaults.borderColor = isDark ? "rgba(255,255,255,0.08)" : "rgba(0,0,0,0.08)";
}
