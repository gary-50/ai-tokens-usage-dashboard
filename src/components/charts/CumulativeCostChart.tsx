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
import { fmtCost, fmtCostExact } from "../../lib/format";
import { goldSolid, goldFill, emeraldSolid, emeraldFill } from "../../lib/colors";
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

export default function CumulativeCostChart({ data, derivedData, isDark }: Props) {
  const [range, setRange] = useState("all");

  const filteredDates = useMemo(
    () => filterDateKeysByRange(derivedData.sortedCostDates, range),
    [derivedData.sortedCostDates, range],
  );

  const { claudeCumulative, codexCumulative, totalCumulative } = useMemo(() => {
    // Sum daily costs from the derived maps
    const allCostDates = derivedData.sortedCostDates;
    let claudeDailySum = 0;
    let codexDailySum = 0;
    for (const date of allCostDates) {
      claudeDailySum += derivedData.claudeDailyCostMap[date] || 0;
      codexDailySum += derivedData.codexDailyCostMap[date] || 0;
    }

    // The authoritative totals from the backend may be higher than the sum of
    // daily records (e.g. some Claude daily logs are missing). Distribute the
    // gap as a baseline offset so the cumulative curve ends at the real total.
    const claudeGap = Math.max(0, data.claudeTotalCost - claudeDailySum);
    const codexGap = Math.max(0, data.codexTotalCost - codexDailySum);

    let claudeSum = claudeGap;
    let codexSum = codexGap;
    const claude: number[] = [];
    const codex: number[] = [];
    const total: number[] = [];
    for (const date of filteredDates) {
      claudeSum += derivedData.claudeDailyCostMap[date] || 0;
      codexSum += derivedData.codexDailyCostMap[date] || 0;
      claude.push(claudeSum);
      codex.push(codexSum);
      total.push(claudeSum + codexSum);
    }
    return { claudeCumulative: claude, codexCumulative: codex, totalCumulative: total };
  }, [data.claudeTotalCost, data.codexTotalCost, derivedData.claudeDailyCostMap, derivedData.codexDailyCostMap, derivedData.sortedCostDates, filteredDates]);

  const finalTotal = totalCumulative.length > 0 ? totalCumulative[totalCumulative.length - 1] : 0;

  // Find milestone dates
  const milestones = useMemo(() => {
    const result: { label: string; index: number }[] = [];
    const thresholds = [1, 5, 10, 25, 50, 100, 250, 500, 1000];
    let nextIdx = 0;
    for (let i = 0; i < totalCumulative.length; i++) {
      while (nextIdx < thresholds.length && totalCumulative[i] >= thresholds[nextIdx]) {
        result.push({ label: `$${thresholds[nextIdx]}`, index: i });
        nextIdx++;
      }
    }
    return result;
  }, [totalCumulative]);

  const summary = useMemo(
    () => () => {
      const milestoneText = milestones.length > 0
        ? ` Milestones: ${milestones.map((m) => `${m.label} on ${filteredDates[m.index]}`).join(", ")}.`
        : "";
      return `Cumulative spend: $${fmtCostExact(finalTotal)}.${milestoneText}`;
    },
    [filteredDates, finalTotal, milestones],
  );

  const chartData = useMemo<ChartData<"line">>(
    () => ({
      labels: filteredDates.map((d) => d.slice(5)),
      datasets: [
        {
          label: "Total",
          data: totalCumulative,
          borderColor: isDark ? "rgba(255,255,255,0.85)" : "rgba(30,30,30,0.85)",
          backgroundColor: "transparent",
          borderWidth: 2.5,
          pointRadius: 0,
          pointHoverRadius: 4,
          tension: 0.2,
        },
        {
          label: "Claude Code",
          data: claudeCumulative,
          borderColor: goldSolid,
          backgroundColor: goldFill,
          borderWidth: 1.5,
          pointRadius: 0,
          pointHoverRadius: 3,
          tension: 0.2,
          fill: true,
        },
        {
          label: "Codex",
          data: codexCumulative,
          borderColor: emeraldSolid,
          backgroundColor: emeraldFill,
          borderWidth: 1.5,
          pointRadius: 0,
          pointHoverRadius: 3,
          tension: 0.2,
          fill: true,
        },
      ],
    }),
    [claudeCumulative, codexCumulative, filteredDates, isDark, totalCumulative],
  );

  const chartOptions = useMemo<ChartOptions<"line">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      interaction: { mode: "index" as const, intersect: false },
      scales: {
        x: { ticks: { maxRotation: 60, font: { size: 8 }, color: getTextColor(isDark) } },
        y: {
          title: { display: true, text: "Cumulative Cost (USD)", color: getTextColor(isDark) },
          ticks: { callback: (v) => fmtCost(Number(v)), color: getTextColor(isDark) },
          grid: { color: getThemeGridColor(isDark) },
        },
      },
      plugins: {
        legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
        tooltip: {
          ...getTooltipStyle(isDark),
          callbacks: {
            label: (ctx) => `${ctx.dataset.label}: $${fmtCostExact(ctx.raw as number)}`,
          },
        },
      },
    }),
    [isDark],
  );

  return (
    <ChartCard
      title="Cumulative Cost"
      badge="Cost"
      badgeType="cost"
      description="Running total spend over time with milestones"
      summary={summary}
      timeFilter={{ ranges: RANGES, active: range, onChange: setRange }}
    >
      {(visible) => (visible ? <Line data={chartData} options={chartOptions} /> : null)}
    </ChartCard>
  );
}
