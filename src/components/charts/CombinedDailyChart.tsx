import { useMemo, useState } from "react";
        import { Bar } from "react-chartjs-2";
        import type { ChartData, ChartOptions } from "chart.js";
        import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
        import {
          filterDateKeysByRange,
          getThemeGridColor,
          getTextColor,
          getTooltipStyle,
        } from "../../lib/chartUtils";
        import {
          fmtCost,
          fmtNum,
          fmtTokenDetail,
          fmtTokenTick,
          fmtTokenWithTotalCost,
        } from "../../lib/format";
        import { green, greenLight, purple, purpleLight } from "../../lib/colors";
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

        export default function CombinedDailyChart({ derivedData, isDark }: Props) {
          const [range, setRange] = useState("all");

          const filteredDates = useMemo(
            () => filterDateKeysByRange(derivedData.sortedTokenDates, range),
            [derivedData.sortedTokenDates, range],
          );
          const claudeValues = useMemo(
            () => filteredDates.map((date) => derivedData.claudeDailyTokenMap[date] || 0),
            [derivedData.claudeDailyTokenMap, filteredDates],
          );
          const codexValues = useMemo(
            () => filteredDates.map((date) => derivedData.codexDailyTokenMap[date] || 0),
            [derivedData.codexDailyTokenMap, filteredDates],
          );
          const totalTokens = useMemo(
            () => claudeValues.reduce((sum, value) => sum + value, 0) + codexValues.reduce((sum, value) => sum + value, 0),
            [claudeValues, codexValues],
          );
          const avgDaily = filteredDates.length > 0 ? totalTokens / filteredDates.length : 0;

          const summary = useMemo(
            () => () =>
              `Total: ${fmtNum(totalTokens)} tokens across ${filteredDates.length} days. Daily average: ${fmtNum(Math.round(avgDaily))} tokens.`,
            [avgDaily, filteredDates.length, totalTokens],
          );

          const chartData = useMemo<ChartData<"bar">>(
            () => ({
              labels: filteredDates.map((date) => date.slice(5)),
              datasets: [
                {
                  label: "Claude Code Token",
                  data: claudeValues,
                  backgroundColor: purpleLight,
                  borderColor: purple,
                  borderWidth: 1,
                },
                {
                  label: "Codex Token",
                  data: codexValues,
                  backgroundColor: greenLight,
                  borderColor: green,
                  borderWidth: 1,
                },
              ],
            }),
            [claudeValues, codexValues, filteredDates],
          );

          const chartOptions = useMemo<ChartOptions<"bar">>(
            () => ({
              responsive: true,
              maintainAspectRatio: false,
              scales: {
                x: {
                  stacked: true,
                  ticks: { maxRotation: 60, font: { size: 8 }, color: getTextColor(isDark) },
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
                legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
                tooltip: {
                  ...getTooltipStyle(isDark),
                  callbacks: {
                    label: (context) => {
                      const date = filteredDates[context.dataIndex] || "";
                      const cost = context.datasetIndex === 0
                        ? derivedData.claudeDailyCostMap[date] || 0
                        : derivedData.codexDailyCostMap[date] || 0;
                      return fmtTokenWithTotalCost(
                        context.dataset.label ?? "",
                        context.raw as number,
                        cost,
                      );
                    },
                    afterBody: (items) => {
                      const date = filteredDates[items[0]?.dataIndex ?? -1] || "";
                      const total = items.reduce((sum, item) => sum + ((item.raw as number) || 0), 0);
                      const totalCost =
                        (derivedData.claudeDailyCostMap[date] || 0) +
                        (derivedData.codexDailyCostMap[date] || 0);
                      return `
Total: ${fmtTokenDetail(total)}  ≈ ${fmtCost(totalCost)}`;
                    },
                  },
                },
              },
            }),
            [derivedData.claudeDailyCostMap, derivedData.codexDailyCostMap, filteredDates, isDark],
          );

          return (
            <ChartCard
              title="Combined Daily Tokens"
              badge="Both"
              badgeType="both"
              description="Claude + Codex tokens per day"
              summary={summary}
              timeFilter={{ ranges: RANGES, active: range, onChange: setRange }}
            >
              {(visible) => (visible ? <Bar data={chartData} options={chartOptions} /> : null)}
            </ChartCard>
          );
        }
