import { useMemo } from "react";
        import { Bar } from "react-chartjs-2";
        import type { ChartData, ChartOptions } from "chart.js";
        import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
        import { getThemeGridColor, getTextColor, getTooltipStyle } from "../../lib/chartUtils";
        import { fmtCost } from "../../lib/format";
        import { emeraldBar, emeraldBorder, goldBar, goldBorder } from "../../lib/colors";
        import ChartCard from "../ChartCard";

        interface Props {
          derivedData: DashboardDerivedData;
          isDark: boolean;
        }

        export default function MonthlyCostChart({ derivedData, isDark }: Props) {
          const totalClaude = useMemo(
            () => derivedData.monthlyCostLabels.reduce((sum, label) => sum + derivedData.monthlyCostTotals[label].claude, 0),
            [derivedData.monthlyCostLabels, derivedData.monthlyCostTotals],
          );
          const totalCodex = useMemo(
            () => derivedData.monthlyCostLabels.reduce((sum, label) => sum + derivedData.monthlyCostTotals[label].codex, 0),
            [derivedData.monthlyCostLabels, derivedData.monthlyCostTotals],
          );

          const summary = useMemo(
            () => () =>
              `${derivedData.monthlyCostLabels.length} months. Claude: ${fmtCost(totalClaude)}, Codex: ${fmtCost(totalCodex)}. Total: ${fmtCost(totalClaude + totalCodex)}.`,
            [derivedData.monthlyCostLabels.length, totalClaude, totalCodex],
          );

          const chartData = useMemo<ChartData<"bar">>(
            () => ({
              labels: derivedData.monthlyCostLabels,
              datasets: [
                {
                  label: "Claude Code",
                  data: derivedData.monthlyCostLabels.map((label) => derivedData.monthlyCostTotals[label].claude),
                  backgroundColor: goldBar,
                  borderColor: goldBorder,
                  borderWidth: 1,
                },
                {
                  label: "Codex",
                  data: derivedData.monthlyCostLabels.map((label) => derivedData.monthlyCostTotals[label].codex),
                  backgroundColor: emeraldBar,
                  borderColor: emeraldBorder,
                  borderWidth: 1,
                },
              ],
            }),
            [derivedData.monthlyCostLabels, derivedData.monthlyCostTotals],
          );

          const chartOptions = useMemo<ChartOptions<"bar">>(
            () => ({
              responsive: true,
              maintainAspectRatio: false,
              scales: {
                x: { ticks: { color: getTextColor(isDark) } },
                y: {
                  title: { display: true, text: "USD", color: getTextColor(isDark) },
                  ticks: { callback: (value) => fmtCost(Number(value)), color: getTextColor(isDark) },
                  grid: { color: getThemeGridColor(isDark) },
                },
              },
              plugins: {
                legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
                tooltip: {
                  ...getTooltipStyle(isDark),
                  callbacks: {
                    label: (context) => `${context.dataset.label ?? ""}: ${fmtCost(context.raw as number)}`,
                    afterBody: (items) => {
                      const total = items.reduce((sum, item) => sum + ((item.raw as number) || 0), 0);
                      return `
Total: ${fmtCost(total)}`;
                    },
                  },
                },
              },
            }),
            [isDark],
          );

          return (
            <ChartCard
              title="Monthly Cost Comparison"
              badge="Cost"
              badgeType="cost"
              description="Claude vs Codex monthly cost"
              summary={summary}
            >
              {(visible) => (visible ? <Bar data={chartData} options={chartOptions} /> : null)}
            </ChartCard>
          );
        }
