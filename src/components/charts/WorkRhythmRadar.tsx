import { useMemo } from "react";
import { Radar } from "react-chartjs-2";
import type { ChartData, ChartOptions } from "chart.js";
import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import { getTextColor, getTooltipStyle } from "../../lib/chartUtils";
import { purple, purpleLight, green, greenLight } from "../../lib/colors";
import { fmtExact } from "../../lib/format";
import ChartCard from "../ChartCard";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

const HOUR_LABELS = Array.from({ length: 24 }, (_, i) => `${i}:00`);

export default function WorkRhythmRadar({ derivedData, isDark }: Props) {
  // Normalize hour series to percentages for better radar shape
  const { claudeNorm, codexNorm, claudeMax, codexMax } = useMemo(() => {
    const cMax = Math.max(...derivedData.claudeHourSeries, 1);
    const xMax = Math.max(...derivedData.codexHourSeries, 1);
    return {
      claudeNorm: derivedData.claudeHourSeries.map((v) => (v / cMax) * 100),
      codexNorm: derivedData.codexHourSeries.map((v) => (v / xMax) * 100),
      claudeMax: cMax,
      codexMax: xMax,
    };
  }, [derivedData.claudeHourSeries, derivedData.codexHourSeries]);

  // Find peak hours
  const claudePeak = useMemo(() => {
    let maxIdx = 0;
    for (let i = 1; i < derivedData.claudeHourSeries.length; i++) {
      if (derivedData.claudeHourSeries[i] > derivedData.claudeHourSeries[maxIdx]) maxIdx = i;
    }
    return maxIdx;
  }, [derivedData.claudeHourSeries]);

  const codexPeak = useMemo(() => {
    let maxIdx = 0;
    for (let i = 1; i < derivedData.codexHourSeries.length; i++) {
      if (derivedData.codexHourSeries[i] > derivedData.codexHourSeries[maxIdx]) maxIdx = i;
    }
    return maxIdx;
  }, [derivedData.codexHourSeries]);

  // Determine work pattern
  const pattern = useMemo(() => {
    const allSeries = derivedData.claudeHourSeries.map(
      (v, i) => v + derivedData.codexHourSeries[i],
    );
    const nightSum = allSeries.slice(0, 6).reduce((s, v) => s + v, 0) + allSeries.slice(22).reduce((s, v) => s + v, 0);
    const morningSum = allSeries.slice(6, 12).reduce((s, v) => s + v, 0);
    const afternoonSum = allSeries.slice(12, 18).reduce((s, v) => s + v, 0);
    const eveningSum = allSeries.slice(18, 22).reduce((s, v) => s + v, 0);
    const total = nightSum + morningSum + afternoonSum + eveningSum;
    if (total === 0) return "No data";
    if (nightSum / total > 0.3) return "Night Owl 🦉";
    if (morningSum / total > 0.4) return "Early Bird 🐦";
    if (eveningSum / total > 0.35) return "Evening Coder 🌙";
    return "Balanced ⚖️";
  }, [derivedData.claudeHourSeries, derivedData.codexHourSeries]);

  const summary = useMemo(
    () => () => `Pattern: ${pattern}. Claude peak: ${claudePeak}:00 (${fmtExact(claudeMax)} sessions). Codex peak: ${codexPeak}:00 (${fmtExact(codexMax)} sessions).`,
    [claudeMax, claudePeak, codexMax, codexPeak, pattern],
  );

  const chartData = useMemo<ChartData<"radar">>(
    () => ({
      labels: HOUR_LABELS,
      datasets: [
        {
          label: "Claude Code",
          data: claudeNorm,
          borderColor: purple,
          backgroundColor: purpleLight,
          borderWidth: 2,
          pointRadius: 1,
          pointHoverRadius: 4,
        },
        {
          label: "Codex",
          data: codexNorm,
          borderColor: green,
          backgroundColor: greenLight,
          borderWidth: 2,
          pointRadius: 1,
          pointHoverRadius: 4,
        },
      ],
    }),
    [claudeNorm, codexNorm],
  );

  const chartOptions = useMemo<ChartOptions<"radar">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      scales: {
        r: {
          beginAtZero: true,
          max: 100,
          ticks: {
            display: false,
            stepSize: 25,
          },
          grid: {
            color: isDark ? "rgba(255,255,255,0.08)" : "rgba(0,0,0,0.08)",
          },
          angleLines: {
            color: isDark ? "rgba(255,255,255,0.08)" : "rgba(0,0,0,0.08)",
          },
          pointLabels: {
            font: { size: 9 },
            color: getTextColor(isDark),
          },
        },
      },
      plugins: {
        legend: { position: "top" as const, labels: { color: getTextColor(isDark) } },
        tooltip: {
          ...getTooltipStyle(isDark),
          callbacks: {
            label: (ctx) => {
              const hourIdx = ctx.dataIndex;
              const actual = ctx.datasetIndex === 0
                ? derivedData.claudeHourSeries[hourIdx]
                : derivedData.codexHourSeries[hourIdx];
              return `${ctx.dataset.label}: ${fmtExact(actual)} sessions`;
            },
          },
        },
      },
    }),
    [derivedData.claudeHourSeries, derivedData.codexHourSeries, isDark],
  );

  return (
    <ChartCard
      title="Work Rhythm"
      badge="Both"
      badgeType="both"
      description={`24-hour activity radar — ${pattern}`}
      summary={summary}
    >
      {(visible) =>
        visible ? (
          <div style={{ display: "flex", justifyContent: "center", width: "100%", height: "100%" }}>
            <div style={{ width: "100%", maxWidth: 420, aspectRatio: "1 / 1" }}>
              <Radar data={chartData} options={chartOptions} />
            </div>
          </div>
        ) : null
      }
    </ChartCard>
  );
}
