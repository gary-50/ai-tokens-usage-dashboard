import { useMemo } from "react";
import { Doughnut } from "react-chartjs-2";
import type { ChartData, ChartOptions } from "chart.js";
import { getTextColor, getTooltipStyle } from "../../lib/chartUtils";
import { fmtCost, fmtNum, fmtTokenDetail } from "../../lib/format";
import ChartCard from "../ChartCard";

interface DistributionRow {
  name: string;
  tokens: number;
  cost: number;
}

interface Props {
  title: string;
  badge: string;
  badgeType: "claude" | "codex";
  description: string;
  rows: DistributionRow[];
  colors: string[];
  isDark: boolean;
}

export default function ModelDistributionPie({
  title,
  badge,
  badgeType,
  description,
  rows,
  colors,
  isDark,
}: Props) {
  const totalTokens = useMemo(
    () => rows.reduce((sum, row) => sum + row.tokens, 0),
    [rows],
  );
  const totalCost = useMemo(
    () => rows.reduce((sum, row) => sum + row.cost, 0),
    [rows],
  );

  const summary = useMemo(
    () =>
      (_visible: boolean) =>
        `${rows.length} models, ${fmtNum(totalTokens)} total tokens. Total cost: ${fmtCost(totalCost)}.`,
    [rows.length, totalCost, totalTokens],
  );

  const chartData = useMemo<ChartData<"doughnut">>(
    () => ({
      labels: rows.map(
        (row) => `${row.name} (${fmtNum(row.tokens)}, ${fmtCost(row.cost)})`,
      ),
      datasets: [
        {
          data: rows.map((row) => row.tokens),
          backgroundColor: colors.slice(0, rows.length),
          borderWidth: 0,
        },
      ],
    }),
    [colors, rows],
  );

  const chartOptions = useMemo<ChartOptions<"doughnut">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      cutout: "55%",
      plugins: {
        legend: {
          position: "right" as const,
          labels: {
            font: { size: 11 },
            padding: 12,
            color: getTextColor(isDark),
          },
        },
        tooltip: {
          ...getTooltipStyle(isDark),
          callbacks: {
            label: (context) => {
              const row = rows[context.dataIndex];
              const pct = totalTokens > 0
                ? (((context.raw as number) / totalTokens) * 100).toFixed(1)
                : "0.0";
              return `${fmtTokenDetail(context.raw as number)} (${pct}%)  ≈ ${fmtCost(row?.cost || 0)}`;
            },
          },
        },
      },
    }),
    [isDark, rows, totalTokens],
  );

  return (
    <ChartCard
      title={title}
      badge={badge}
      badgeType={badgeType}
      description={description}
      summary={summary}
    >
      {(visible) => (visible ? <Doughnut data={chartData} options={chartOptions} /> : null)}
    </ChartCard>
  );
}
