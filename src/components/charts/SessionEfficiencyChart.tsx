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
import { fmtNum, fmtCost, fmtExact } from "../../lib/format";
import { purple, orange, teal } from "../../lib/colors";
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

export default function SessionEfficiencyChart({ data, derivedData, isDark }: Props) {
  const [range, setRange] = useState("all");

  // Build per-day Claude-only session/msg/tool/token maps
  const dailyMap = useMemo(() => {
    const map: Record<string, { msg: number; sess: number; tool: number; tokens: number; cost: number }> = {};
    for (const d of data.claudeDaily) {
      map[d.date] = { msg: d.msg, sess: d.sess, tool: d.tool, tokens: 0, cost: 0 };
    }
    // Merge token data
    for (const date of derivedData.sortedTokenDates) {
      const tokens = derivedData.claudeDailyTokenMap[date] || 0;
      const cost = derivedData.claudeDailyCostMap[date] || 0;
      if (map[date]) {
        map[date].tokens = tokens;
        map[date].cost = cost;
      }
    }
    return map;
  }, [data.claudeDaily, derivedData]);

  const filteredDates = useMemo(() => {
    const allDates = Object.keys(dailyMap).sort();
    return filterDateKeysByRange(allDates, range);
  }, [dailyMap, range]);

  const tokensPerSession = useMemo(
    () => filteredDates.map((d) => {
      const entry = dailyMap[d];
      return entry && entry.sess > 0 ? Math.round(entry.tokens / entry.sess) : 0;
    }),
    [dailyMap, filteredDates],
  );

  const costPerSession = useMemo(
    () => filteredDates.map((d) => {
      const entry = dailyMap[d];
      return entry && entry.sess > 0 ? entry.cost / entry.sess : 0;
    }),
    [dailyMap, filteredDates],
  );

  const toolsPerSession = useMemo(
    () => filteredDates.map((d) => {
      const entry = dailyMap[d];
      return entry && entry.sess > 0 ? entry.tool / entry.sess : 0;
    }),
    [dailyMap, filteredDates],
  );

  const msgsPerSession = useMemo(
    () => filteredDates.map((d) => {
      const entry = dailyMap[d];
      return entry && entry.sess > 0 ? entry.msg / entry.sess : 0;
    }),
    [dailyMap, filteredDates],
  );

  const avgTokensPerSess = useMemo(() => {
    const totalSess = filteredDates.reduce((s, d) => s + (dailyMap[d]?.sess || 0), 0);
    const totalTokens = filteredDates.reduce((s, d) => s + (dailyMap[d]?.tokens || 0), 0);
    return totalSess > 0 ? Math.round(totalTokens / totalSess) : 0;
  }, [dailyMap, filteredDates]);

  const avgCostPerSess = useMemo(() => {
    const totalSess = filteredDates.reduce((s, d) => s + (dailyMap[d]?.sess || 0), 0);
    const totalCost = filteredDates.reduce((s, d) => s + (dailyMap[d]?.cost || 0), 0);
    return totalSess > 0 ? totalCost / totalSess : 0;
  }, [dailyMap, filteredDates]);

  const summary = useMemo(
    () => () => `Avg ${fmtNum(avgTokensPerSess)} tokens/session, ${fmtCost(avgCostPerSess)} cost/session across ${filteredDates.length} days.`,
    [avgCostPerSess, avgTokensPerSess, filteredDates.length],
  );

  const chartData = useMemo<ChartData<"line">>(
    () => ({
      labels: filteredDates.map((d) => d.slice(5)),
      datasets: [
        {
          label: "Tokens / Session",
          data: tokensPerSession,
          borderColor: purple,
          backgroundColor: "transparent",
          borderWidth: 2,
          pointRadius: 0,
          pointHoverRadius: 4,
          tension: 0.3,
          yAxisID: "y",
        },
        {
          label: "Tools / Session",
          data: toolsPerSession,
          borderColor: teal,
          backgroundColor: "transparent",
          borderWidth: 1.5,
          pointRadius: 0,
          pointHoverRadius: 3,
          tension: 0.3,
          yAxisID: "y1",
        },
        {
          label: "Msgs / Session",
          data: msgsPerSession,
          borderColor: orange,
          backgroundColor: "transparent",
          borderWidth: 1.5,
          pointRadius: 0,
          pointHoverRadius: 3,
          tension: 0.3,
          yAxisID: "y1",
        },
      ],
    }),
    [filteredDates, msgsPerSession, tokensPerSession, toolsPerSession],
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
          title: { display: true, text: "Tokens / Session", color: getTextColor(isDark) },
          ticks: { callback: (v) => fmtNum(Number(v)), color: getTextColor(isDark) },
          grid: { color: getThemeGridColor(isDark) },
        },
        y1: {
          type: "linear" as const,
          position: "right" as const,
          title: { display: true, text: "Count / Session", color: getTextColor(isDark) },
          ticks: { color: getTextColor(isDark) },
          grid: { drawOnChartArea: false },
        },
      },
      plugins: {
        legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
        tooltip: {
          ...getTooltipStyle(isDark),
          callbacks: {
            label: (ctx) => {
              const val = ctx.raw as number;
              if (ctx.dataset.label === "Tokens / Session") return `${ctx.dataset.label}: ${fmtExact(Math.round(val))}`;
              return `${ctx.dataset.label}: ${val.toFixed(1)}`;
            },
            afterBody: (items) => {
              const idx = items[0]?.dataIndex ?? -1;
              if (idx < 0) return "";
              const cost = costPerSession[idx] || 0;
              return `\nCost / Session: ${fmtCost(cost)}`;
            },
          },
        },
      },
    }),
    [costPerSession, isDark],
  );

  return (
    <ChartCard
      title="Session Efficiency"
      badge="Claude"
      badgeType="claude"
      description="Tokens, messages, and tool calls per session"
      summary={summary}
      timeFilter={{ ranges: RANGES, active: range, onChange: setRange }}
    >
      {(visible) => (visible ? <Line data={chartData} options={chartOptions} /> : null)}
    </ChartCard>
  );
}
