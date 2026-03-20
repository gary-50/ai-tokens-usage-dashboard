import { useMemo, useState } from "react";
import { Line } from "react-chartjs-2";
import type { ChartData, ChartOptions } from "chart.js";
import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import type { DashboardData } from "../../types/dashboard";
import {
  filterDateKeysByRange,
  getThemeGridColor,
  getTextColor,
  getTooltipStyle,
} from "../../lib/chartUtils";
import { fmtNum } from "../../lib/format";
import { blue, purple, green } from "../../lib/colors";
import ChartCard from "../ChartCard";

const RANGES = [
  { label: "All", value: "all" },
  { label: "180d", value: "180" },
  { label: "90d", value: "90" },
  { label: "30d", value: "30" },
];

interface Props {
  data: DashboardData;
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function IORatioChart({ data, derivedData, isDark }: Props) {
  const [range, setRange] = useState("all");

  // Build per-day input/output from claude model usage daily entries
  // We use the model-level data to compute daily input vs output
  const dailyIO = useMemo(() => {
    const map: Record<string, { input: number; output: number }> = {};

    // Claude: use claudeModelUsage for overall ratio, but we need daily granularity
    // We can approximate from daily tokens + overall input/output ratio per model
    // Actually, we have claudeInputTokens and claudeOutputTokens as totals
    // For daily breakdown, use claudeDailyTokenMap as total and split by global ratio
    const claudeTotal = data.claudeInputTokens + data.claudeOutputTokens + data.claudeCacheTokens;
    const claudeInputRatio = claudeTotal > 0 ? (data.claudeInputTokens + data.claudeCacheTokens) / claudeTotal : 0.5;
    const claudeOutputRatio = claudeTotal > 0 ? data.claudeOutputTokens / claudeTotal : 0.5;

    for (const date of derivedData.sortedTokenDates) {
      const claudeTokens = derivedData.claudeDailyTokenMap[date] || 0;
      const codexTokens = derivedData.codexDailyTokenMap[date] || 0;

      // For codex, use global ratio too
      const codexTotal = data.codexInputTokens + data.codexOutputTokens + data.codexCachedTokens;
      const codexInputRatio = codexTotal > 0 ? (data.codexInputTokens + data.codexCachedTokens) / codexTotal : 0.5;
      const codexOutputRatio = codexTotal > 0 ? data.codexOutputTokens / codexTotal : 0.5;

      const input = claudeTokens * claudeInputRatio + codexTokens * codexInputRatio;
      const output = claudeTokens * claudeOutputRatio + codexTokens * codexOutputRatio;
      map[date] = { input, output };
    }
    return map;
  }, [data, derivedData]);

  const filteredDates = useMemo(
    () => filterDateKeysByRange(derivedData.sortedTokenDates, range),
    [derivedData.sortedTokenDates, range],
  );

  const inputSeries = useMemo(
    () => filteredDates.map((d) => dailyIO[d]?.input || 0),
    [dailyIO, filteredDates],
  );
  const outputSeries = useMemo(
    () => filteredDates.map((d) => dailyIO[d]?.output || 0),
    [dailyIO, filteredDates],
  );
  const ratioSeries = useMemo(
    () => filteredDates.map((d) => {
      const io = dailyIO[d];
      if (!io || io.output === 0) return 0;
      return io.input / io.output;
    }),
    [dailyIO, filteredDates],
  );

  const avgRatio = useMemo(() => {
    const totalInput = inputSeries.reduce((s, v) => s + v, 0);
    const totalOutput = outputSeries.reduce((s, v) => s + v, 0);
    return totalOutput > 0 ? totalInput / totalOutput : 0;
  }, [inputSeries, outputSeries]);

  const summary = useMemo(
    () => () => {
      const interpretation = avgRatio > 2
        ? "Heavy context feeding — you provide a lot of input relative to output."
        : avgRatio > 1
          ? "Balanced usage with slightly more input than output."
          : "Output-heavy — the model generates more than you feed in.";
      return `Average I/O ratio: ${avgRatio.toFixed(2)}x. ${interpretation}`;
    },
    [avgRatio],
  );

  const chartData = useMemo<ChartData<"line">>(
    () => ({
      labels: filteredDates.map((d) => d.slice(5)),
      datasets: [
        {
          label: "Input Tokens",
          data: inputSeries,
          borderColor: purple,
          backgroundColor: "rgba(168,85,247,0.1)",
          borderWidth: 1.5,
          pointRadius: 0,
          pointHoverRadius: 3,
          tension: 0.3,
          fill: true,
          yAxisID: "y",
        },
        {
          label: "Output Tokens",
          data: outputSeries,
          borderColor: green,
          backgroundColor: "rgba(16,185,129,0.1)",
          borderWidth: 1.5,
          pointRadius: 0,
          pointHoverRadius: 3,
          tension: 0.3,
          fill: true,
          yAxisID: "y",
        },
        {
          label: "I/O Ratio",
          data: ratioSeries,
          borderColor: blue,
          backgroundColor: "transparent",
          borderWidth: 2,
          pointRadius: 0,
          pointHoverRadius: 4,
          tension: 0.3,
          yAxisID: "y1",
          borderDash: [4, 4],
        },
      ],
    }),
    [filteredDates, inputSeries, outputSeries, ratioSeries],
  );

  const chartOptions = useMemo<ChartOptions<"line">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      interaction: { mode: "index" as const, intersect: false },
      scales: {
        x: { ticks: { maxRotation: 60, font: { size: 8 }, color: getTextColor(isDark) } },
        y: {
          type: "linear" as const,
          position: "left" as const,
          title: { display: true, text: "Tokens", color: getTextColor(isDark) },
          ticks: { callback: (v) => fmtNum(Number(v)), color: getTextColor(isDark) },
          grid: { color: getThemeGridColor(isDark) },
        },
        y1: {
          type: "linear" as const,
          position: "right" as const,
          title: { display: true, text: "I/O Ratio", color: getTextColor(isDark) },
          ticks: {
            callback: (v) => `${Number(v).toFixed(1)}x`,
            color: getTextColor(isDark),
          },
          grid: { drawOnChartArea: false },
          min: 0,
        },
      },
      plugins: {
        legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
        tooltip: {
          ...getTooltipStyle(isDark),
          callbacks: {
            label: (ctx) => {
              if (ctx.dataset.label === "I/O Ratio") {
                return `I/O Ratio: ${(ctx.raw as number).toFixed(2)}x`;
              }
              return `${ctx.dataset.label}: ${fmtNum(Math.round(ctx.raw as number))}`;
            },
          },
        },
      },
    }),
    [isDark],
  );

  return (
    <ChartCard
      title="Input / Output Ratio"
      badge="Both"
      badgeType="both"
      description={`Daily input vs output tokens — avg ratio ${avgRatio.toFixed(1)}x`}
      summary={summary}
      timeFilter={{ ranges: RANGES, active: range, onChange: setRange }}
    >
      {(visible) => (visible ? <Line data={chartData} options={chartOptions} /> : null)}
    </ChartCard>
  );
}
