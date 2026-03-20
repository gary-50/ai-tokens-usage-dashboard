import { useMemo } from "react";
        import { Bar } from "react-chartjs-2";
        import type { ChartData, ChartOptions } from "chart.js";
        import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
        import { getThemeGridColor, getTextColor, getTooltipStyle } from "../../lib/chartUtils";
        import { green, greenLight, purple, purpleLight } from "../../lib/colors";
        import { fmtExact } from "../../lib/format";
        import ChartCard from "../ChartCard";

        interface Props {
          derivedData: DashboardDerivedData;
          isDark: boolean;
        }

        export default function HourlyChart({ derivedData, isDark }: Props) {
          const totalClaude = useMemo(
            () => derivedData.claudeHourSeries.reduce((sum, value) => sum + value, 0),
            [derivedData.claudeHourSeries],
          );
          const totalCodex = useMemo(
            () => derivedData.codexHourSeries.reduce((sum, value) => sum + value, 0),
            [derivedData.codexHourSeries],
          );
          const peakHour = useMemo(
            () => derivedData.hours.reduce(
              (best, hour, index) => {
                const value = derivedData.claudeHourSeries[index] + derivedData.codexHourSeries[index];
                return value > best.val ? { h: hour, val: value } : best;
              },
              { h: 0, val: 0 },
            ),
            [derivedData.claudeHourSeries, derivedData.codexHourSeries, derivedData.hours],
          );

          const summary = useMemo(
            () => () => `${fmtExact(totalClaude + totalCodex)} total sessions. Peak hour: ${peakHour.h}:00 (${fmtExact(peakHour.val)} sessions).`,
            [peakHour.h, peakHour.val, totalClaude, totalCodex],
          );

          const chartData = useMemo<ChartData<"bar">>(
            () => ({
              labels: derivedData.hours.map((hour) => `${hour}:00`),
              datasets: [
                {
                  label: "Claude Code",
                  data: derivedData.claudeHourSeries,
                  backgroundColor: purpleLight,
                  borderColor: purple,
                  borderWidth: 1,
                  borderRadius: 3,
                },
                {
                  label: "Codex",
                  data: derivedData.codexHourSeries,
                  backgroundColor: greenLight,
                  borderColor: green,
                  borderWidth: 1,
                  borderRadius: 3,
                },
              ],
            }),
            [derivedData.claudeHourSeries, derivedData.codexHourSeries, derivedData.hours],
          );

          const chartOptions = useMemo<ChartOptions<"bar">>(
            () => ({
              responsive: true,
              maintainAspectRatio: false,
              scales: {
                x: { stacked: true, ticks: { font: { size: 9 }, color: getTextColor(isDark) } },
                y: {
                  stacked: true,
                  title: { display: true, text: "Sessions", color: getTextColor(isDark) },
                  ticks: { color: getTextColor(isDark) },
                  grid: { color: getThemeGridColor(isDark) },
                },
              },
              plugins: {
                legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
                tooltip: {
                  ...getTooltipStyle(isDark),
                  callbacks: {
                    afterBody: (items) => {
                      const total = items.reduce((sum, item) => sum + ((item.raw as number) || 0), 0);
                      return `
Total: ${total} sessions`;
                    },
                  },
                },
              },
            }),
            [isDark],
          );

          return (
            <ChartCard
              title="Hourly Distribution"
              badge="Both"
              badgeType="both"
              description="Session count by hour of day"
              summary={summary}
            >
              {(visible) => (visible ? <Bar data={chartData} options={chartOptions} /> : null)}
            </ChartCard>
          );
        }
