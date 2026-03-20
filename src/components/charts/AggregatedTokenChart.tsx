import { useMemo } from "react";
import { Bar } from "react-chartjs-2";
import type { ChartData, ChartOptions } from "chart.js";
import {
  getThemeGridColor,
  getTextColor,
  getTooltipStyle,
} from "../../lib/chartUtils";
import {
  fmtNum,
  fmtTokenTick,
  fmtTokenWithTotalCost,
} from "../../lib/format";
import { green, greenLight, purple, purpleLight } from "../../lib/colors";
import ChartCard from "../ChartCard";

interface Props {
  title: string;
  description: string;
  labels: string[];
  claudeTokens: Record<string, number>;
  codexTokens: Record<string, number>;
  claudeCosts: Record<string, number>;
  codexCosts: Record<string, number>;
  periodLabel: string;
  formatLabel?: (label: string) => string;
  isDark: boolean;
}

export default function AggregatedTokenChart({
  title,
  description,
  labels,
  claudeTokens,
  codexTokens,
  claudeCosts,
  codexCosts,
  periodLabel,
  formatLabel = (label) => label,
  isDark,
}: Props) {
  const chartData = useMemo<ChartData<"bar">>(
    () => ({
      labels: labels.map(formatLabel),
      datasets: [
        {
          label: "Claude Code Token",
          data: labels.map((label) => claudeTokens[label] || 0),
          backgroundColor: purpleLight,
          borderColor: purple,
          borderWidth: 1,
        },
        {
          label: "Codex Token",
          data: labels.map((label) => codexTokens[label] || 0),
          backgroundColor: greenLight,
          borderColor: green,
          borderWidth: 1,
        },
      ],
    }),
    [claudeTokens, codexTokens, formatLabel, labels],
  );

  const totalClaude = useMemo(
    () => labels.reduce((sum, label) => sum + (claudeTokens[label] || 0), 0),
    [claudeTokens, labels],
  );
  const totalCodex = useMemo(
    () => labels.reduce((sum, label) => sum + (codexTokens[label] || 0), 0),
    [codexTokens, labels],
  );

  const summary = useMemo(
    () => () =>
      `${labels.length} ${periodLabel}. Claude: ${fmtNum(totalClaude)} tokens, Codex: ${fmtNum(totalCodex)} tokens.`,
    [labels.length, periodLabel, totalClaude, totalCodex],
  );

  const chartOptions = useMemo<ChartOptions<"bar">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      scales: {
        x: {
          ticks: {
            maxRotation: 60,
            font: { size: 9 },
            color: getTextColor(isDark),
          },
          stacked: periodLabel === "weeks",
        },
        y: {
          stacked: periodLabel === "weeks",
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
              const label = labels[context.dataIndex] || "";
              const cost = context.datasetIndex === 0
                ? claudeCosts[label] || 0
                : codexCosts[label] || 0;
              return fmtTokenWithTotalCost(
                context.dataset.label ?? "",
                context.raw as number,
                cost,
              );
            },
          },
        },
      },
    }),
    [claudeCosts, codexCosts, isDark, labels, periodLabel],
  );

  return (
    <ChartCard
      title={title}
      badge="Both"
      badgeType="both"
      description={description}
      summary={summary}
    >
      {(visible) => (visible ? <Bar data={chartData} options={chartOptions} /> : null)}
    </ChartCard>
  );
}
