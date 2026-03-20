import { useMemo } from "react";
        import { Bar } from "react-chartjs-2";
        import type { ChartData, ChartOptions } from "chart.js";
        import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
        import { getThemeGridColor, getTextColor, getTooltipStyle } from "../../lib/chartUtils";
        import { fmtCost, fmtNum, fmtTokenDetail, fmtTokenTick, fmtTokenTooltip } from "../../lib/format";
        import { green, greenLight, orange, purple, purpleLight } from "../../lib/colors";
        import ChartCard from "../ChartCard";

        interface Props {
          derivedData: DashboardDerivedData;
          isDark: boolean;
        }

        export default function ClaudeTokenBreakdown({ derivedData, isDark }: Props) {
          const rows = derivedData.claudeUsageRows;
          const labels = useMemo(
            () => rows.map((row) => `${row.name} (${fmtNum(row.total)}, ${fmtCost(row.cost)})`),
            [rows],
          );
          const grandTotal = useMemo(
            () => rows.reduce((sum, row) => sum + row.total, 0),
            [rows],
          );

          const summary = useMemo(
            () => () => `${rows.length} models, ${fmtNum(grandTotal)} total tokens. Total cost: ${fmtCost(rows.reduce((sum, row) => sum + row.cost, 0))}.`,
            [grandTotal, rows],
          );

          const chartData = useMemo<ChartData<"bar">>(
            () => ({
              labels,
              datasets: [
                {
                  label: "Cache Read",
                  data: rows.map((row) => row.cacheRead),
                  backgroundColor: "rgba(59,130,246,0.5)",
                  borderColor: "rgba(59,130,246,0.9)",
                  borderWidth: 1,
                },
                {
                  label: "Cache Create",
                  data: rows.map((row) => row.cacheCreate),
                  backgroundColor: "rgba(251,146,60,0.5)",
                  borderColor: orange,
                  borderWidth: 1,
                },
                {
                  label: "Input",
                  data: rows.map((row) => row.input),
                  backgroundColor: purpleLight,
                  borderColor: purple,
                  borderWidth: 1,
                },
                {
                  label: "Output",
                  data: rows.map((row) => row.output),
                  backgroundColor: greenLight,
                  borderColor: green,
                  borderWidth: 1,
                },
              ],
            }),
            [labels, rows],
          );

          const chartOptions = useMemo<ChartOptions<"bar">>(
            () => ({
              responsive: true,
              maintainAspectRatio: false,
              indexAxis: "y" as const,
              interaction: { mode: "index", axis: "y", intersect: false },
              scales: {
                x: {
                  stacked: true,
                  title: { display: true, text: "Tokens", color: getTextColor(isDark) },
                  ticks: { callback: (value) => fmtTokenTick(value as number), color: getTextColor(isDark) },
                  grid: { color: getThemeGridColor(isDark) },
                },
                y: { stacked: true, ticks: { color: getTextColor(isDark) } },
              },
              plugins: {
                legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
                tooltip: {
                  ...getTooltipStyle(isDark),
                  callbacks: {
                    label: (context) => fmtTokenTooltip(context.dataset.label ?? "", context.raw as number),
                    afterBody: (items) => {
                      const row = rows[items[0]?.dataIndex ?? -1];
                      if (!row) return "";
                      return `
Total: ${fmtTokenDetail(row.total)}
≈ Cost: ${fmtCost(row.cost)}`;
                    },
                  },
                },
              },
            }),
            [isDark, rows],
          );

          return (
            <ChartCard
              title="Claude Token Breakdown"
              badge="Claude"
              badgeType="claude"
              description="Input, output, and cache tokens per model"
              summary={summary}
            >
              {(visible) => (visible ? <Bar data={chartData} options={chartOptions} /> : null)}
            </ChartCard>
          );
        }
