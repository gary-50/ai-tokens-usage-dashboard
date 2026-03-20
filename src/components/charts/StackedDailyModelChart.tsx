import { useMemo, useState } from "react";
import { Bar } from "react-chartjs-2";
import type { ChartData, ChartOptions } from "chart.js";
import type { DynamicDailyEntry } from "../../lib/chartUtils";
import {
  filterByDays,
  getThemeGridColor,
  getTextColor,
  getTooltipStyle,
} from "../../lib/chartUtils";
import { fmtNum, fmtTokenTick, fmtTokenWithCost } from "../../lib/format";
import ChartCard from "../ChartCard";

const RANGES = [
  { label: "All", value: "all" },
  { label: "90d", value: "90" },
  { label: "30d", value: "30" },
];

interface Props {
  title: string;
  badge: string;
  badgeType: "claude" | "codex";
  description: string;
  entries: DynamicDailyEntry[];
  modelKeys: string[];
  labelMap: Record<string, string>;
  rateMap: Record<string, number>;
  backgroundColors: string[];
  borderColors: string[];
  isDark: boolean;
}

interface ContentProps extends Props {
  range: string;
}

function buildSummary(entries: DynamicDailyEntry[], modelKeys: string[]): string {
  let totalTokens = 0;
  for (const entry of entries) {
    for (const key of modelKeys) {
      totalTokens += (entry[key] as number) || 0;
    }
  }
  return `${modelKeys.length} models, ${fmtNum(totalTokens)} tokens across ${entries.length} days.`;
}

function StackedDailyModelChartContent({
  entries,
  modelKeys,
  labelMap,
  rateMap,
  backgroundColors,
  borderColors,
  isDark,
  range,
}: ContentProps) {
  const filteredEntries = useMemo(
    () => filterByDays(entries, range),
    [entries, range],
  );

  const chartData = useMemo<ChartData<"bar">>(
    () => ({
      labels: filteredEntries.map((entry) => entry.date.slice(5)),
      datasets: modelKeys.map((modelKey, index) => ({
        label: labelMap[modelKey] || modelKey,
        data: filteredEntries.map((entry) => (entry[modelKey] as number) || 0),
        backgroundColor: backgroundColors[index % backgroundColors.length],
        borderColor: borderColors[index % borderColors.length],
        borderWidth: 1,
      })),
    }),
    [backgroundColors, borderColors, filteredEntries, labelMap, modelKeys],
  );

  const chartOptions = useMemo<ChartOptions<"bar">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      scales: {
        x: {
          stacked: true,
          ticks: {
            maxRotation: 60,
            font: { size: 9 },
            color: getTextColor(isDark),
          },
        },
        y: {
          stacked: true,
          title: { display: true, text: "Tokens", color: getTextColor(isDark) },
          ticks: {
            callback: (value) => fmtTokenTick(value as number),
            color: getTextColor(isDark),
          },
          grid: { color: getThemeGridColor(isDark) },
        },
      },
      plugins: {
        legend: {
          position: "top" as const,
          labels: { color: getTextColor(isDark) },
        },
        tooltip: {
          ...getTooltipStyle(isDark),
          callbacks: {
            label: (context) => {
              const key = modelKeys[context.datasetIndex];
              const rate = rateMap[key] || 0;
              return fmtTokenWithCost(
                context.dataset.label ?? "",
                context.raw as number,
                rate,
              );
            },
          },
        },
      },
    }),
    [isDark, modelKeys, rateMap],
  );

  return <Bar data={chartData} options={chartOptions} />;
}

export default function StackedDailyModelChart(props: Props) {
  const [range, setRange] = useState("all");
  const summary = useMemo(
    () => (_visible: boolean) => buildSummary(filterByDays(props.entries, range), props.modelKeys),
    [props.entries, props.modelKeys, range],
  );

  return (
    <ChartCard
      title={props.title}
      badge={props.badge}
      badgeType={props.badgeType}
      description={props.description}
      summary={summary}
      timeFilter={{ ranges: RANGES, active: range, onChange: setRange }}
    >
      {(visible) =>
        visible ? (
          <StackedDailyModelChartContent
            {...props}
            range={range}
          />
        ) : null
      }
    </ChartCard>
  );
}
