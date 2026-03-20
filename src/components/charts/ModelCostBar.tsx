import { useMemo } from "react";
import { Bar } from "react-chartjs-2";
import type { ChartData, ChartOptions } from "chart.js";
import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import { getThemeGridColor, getTextColor, getTooltipStyle } from "../../lib/chartUtils";
import { fmtCost } from "../../lib/format";
import { green, greenLight, purple, purpleLight } from "../../lib/colors";
import ChartCard from "../ChartCard";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function ModelCostBar({ derivedData, isDark }: Props) {
  const totalCost = useMemo(
    () => derivedData.modelCostItems.reduce((sum, item) => sum + item.cost, 0),
    [derivedData.modelCostItems],
  );

  const summary = useMemo(
    () => () =>
      `${derivedData.modelCostItems.length} models. Total: ${fmtCost(totalCost)}. Top: ${derivedData.modelCostItems[0]?.name ?? "N/A"} (${fmtCost(derivedData.modelCostItems[0]?.cost ?? 0)}).`,
    [derivedData.modelCostItems, totalCost],
  );

  const chartData = useMemo<ChartData<"bar">>(
    () => ({
      labels: derivedData.modelCostItems.map((item) => `${item.name} (${fmtCost(item.cost)})`),
      datasets: [
        {
          label: "Cost",
          data: derivedData.modelCostItems.map((item) => item.cost),
          backgroundColor: derivedData.modelCostItems.map((item) => item.platform === "claude" ? purpleLight : greenLight),
          borderColor: derivedData.modelCostItems.map((item) => item.platform === "claude" ? purple : green),
          borderWidth: 1,
        },
      ],
    }),
    [derivedData.modelCostItems],
  );

  const chartOptions = useMemo<ChartOptions<"bar">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      indexAxis: "y" as const,
      interaction: { mode: "index", axis: "y", intersect: false },
      scales: {
        x: {
          title: { display: true, text: "USD", color: getTextColor(isDark) },
          ticks: { callback: (value) => fmtCost(Number(value)), color: getTextColor(isDark) },
          grid: { color: getThemeGridColor(isDark) },
        },
        y: { ticks: { font: { size: 11 }, color: getTextColor(isDark) } },
      },
      plugins: {
        legend: { display: false },
        tooltip: {
          ...getTooltipStyle(isDark),
          callbacks: {
            label: (context) => fmtCost(context.raw as number),
          },
        },
      },
    }),
    [isDark],
  );

  return (
    <ChartCard
      title="Model Cost Ranking"
      badge="Cost"
      badgeType="cost"
      description="All models ranked by estimated cost"
      reserveControlSpace
      summary={summary}
    >
      {(visible) => (visible ? <Bar data={chartData} options={chartOptions} /> : null)}
    </ChartCard>
  );
}
