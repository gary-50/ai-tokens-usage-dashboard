import { useMemo, useState } from "react";
        import { Line } from "react-chartjs-2";
        import type { ChartData, ChartOptions } from "chart.js";
        import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
        import {
          filterDateKeysByRange,
          getThemeGridColor,
          getTextColor,
          getTooltipStyle,
        } from "../../lib/chartUtils";
        import { fmtCost } from "../../lib/format";
        import { emeraldFill, emeraldSolid, goldFill, goldSolid } from "../../lib/colors";
        import ChartCard from "../ChartCard";

        const RANGES = [
          { label: "All", value: "all" },
          { label: "180d", value: "180" },
          { label: "90d", value: "90" },
          { label: "30d", value: "30" },
        ];

        interface Props {
          derivedData: DashboardDerivedData;
          isDark: boolean;
        }

        export default function DailyCostChart({ derivedData, isDark }: Props) {
          const [range, setRange] = useState("all");

          const filteredDates = useMemo(
            () => filterDateKeysByRange(derivedData.sortedCostDates, range),
            [derivedData.sortedCostDates, range],
          );
          const claudeValues = useMemo(
            () => filteredDates.map((date) => derivedData.claudeDailyCostMap[date] || 0),
            [derivedData.claudeDailyCostMap, filteredDates],
          );
          const codexValues = useMemo(
            () => filteredDates.map((date) => derivedData.codexDailyCostMap[date] || 0),
            [derivedData.codexDailyCostMap, filteredDates],
          );
          const totalCost = useMemo(
            () => claudeValues.reduce((sum, value) => sum + value, 0) + codexValues.reduce((sum, value) => sum + value, 0),
            [claudeValues, codexValues],
          );

          const summary = useMemo(
            () => () => `Total cost: ${fmtCost(totalCost)} across ${filteredDates.length} days.`,
            [filteredDates.length, totalCost],
          );

          const chartData = useMemo<ChartData<"line">>(
            () => ({
              labels: filteredDates.map((date) => date.slice(5)),
              datasets: [
                {
                  label: "Claude Code",
                  data: claudeValues,
                  borderColor: goldSolid,
                  backgroundColor: goldFill,
                  borderWidth: 2,
                  pointRadius: 0,
                  pointHoverRadius: 4,
                  tension: 0.3,
                  fill: true,
                },
                {
                  label: "Codex",
                  data: codexValues,
                  borderColor: emeraldSolid,
                  backgroundColor: emeraldFill,
                  borderWidth: 2,
                  pointRadius: 0,
                  pointHoverRadius: 4,
                  tension: 0.3,
                  fill: true,
                },
              ],
            }),
            [claudeValues, codexValues, filteredDates],
          );

          const chartOptions = useMemo<ChartOptions<"line">>(
            () => ({
              responsive: true,
              maintainAspectRatio: false,
              scales: {
                x: { ticks: { maxRotation: 60, font: { size: 8 }, color: getTextColor(isDark) } },
                y: {
                  title: { display: true, text: "Cost (USD)", color: getTextColor(isDark) },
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
              title="Daily Cost Trend"
              badge="Cost"
              badgeType="cost"
              description="Estimated daily cost for Claude and Codex"
              summary={summary}
              timeFilter={{ ranges: RANGES, active: range, onChange: setRange }}
            >
              {(visible) => (visible ? <Line data={chartData} options={chartOptions} /> : null)}
            </ChartCard>
          );
        }
