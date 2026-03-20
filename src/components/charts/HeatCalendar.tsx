import { useMemo } from "react";
import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import { getTextColor } from "../../lib/chartUtils";
import { fmtNum, fmtCost, parseYmd } from "../../lib/format";
import ChartCard from "../ChartCard";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

const WEEKDAY_LABELS = ["Mon", "", "Wed", "", "Fri", "", "Sun"];
const MONTH_NAMES = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

const LEFT_PAD = 32;
const TOP_PAD = 20;
const LEGEND_H = 22;

function getColor(value: number, max: number, isDark: boolean): string {
  if (value === 0) return isDark ? "rgba(255,255,255,0.06)" : "rgba(0,0,0,0.06)";
  const ratio = Math.min(value / max, 1);
  if (ratio < 0.25) return isDark ? "rgba(168,85,247,0.25)" : "rgba(168,85,247,0.2)";
  if (ratio < 0.5) return isDark ? "rgba(168,85,247,0.45)" : "rgba(168,85,247,0.4)";
  if (ratio < 0.75) return isDark ? "rgba(168,85,247,0.7)" : "rgba(168,85,247,0.65)";
  return isDark ? "rgba(168,85,247,0.95)" : "rgba(168,85,247,0.9)";
}

interface CellData {
  date: string;
  tokens: number;
  cost: number;
  col: number;
  row: number;
}

export default function HeatCalendar({ derivedData, isDark }: Props) {
  const { cells, weeks, maxTokens, monthMarkers } = useMemo(() => {
    const dates = derivedData.sortedTokenDates;
    if (dates.length === 0) return { cells: [], weeks: 0, maxTokens: 0, monthMarkers: [] };

    const firstDate = parseYmd(dates[0]);
    const lastDate = parseYmd(dates[dates.length - 1]);
    if (!firstDate || !lastDate) return { cells: [], weeks: 0, maxTokens: 0, monthMarkers: [] };

    const tokenMap = derivedData.claudeDailyTokenMap;
    const codexMap = derivedData.codexDailyTokenMap;
    const claudeCostMap = derivedData.claudeDailyCostMap;
    const codexCostMap = derivedData.codexDailyCostMap;

    const startDay = new Date(firstDate);
    const dow = startDay.getDay();
    startDay.setDate(startDay.getDate() - ((dow + 6) % 7));

    const endDay = new Date(lastDate);

    const result: CellData[] = [];
    let maxVal = 0;
    const markers: { label: string; col: number }[] = [];
    let lastMonth = -1;

    const cursor = new Date(startDay);
    let col = 0;
    while (cursor <= endDay) {
      const row = (cursor.getDay() + 6) % 7;
      if (row === 0 && cursor.getMonth() !== lastMonth) {
        markers.push({ label: MONTH_NAMES[cursor.getMonth()], col });
        lastMonth = cursor.getMonth();
      }
      const pad = (n: number) => String(n).padStart(2, "0");
      const key = cursor.getFullYear() + "-" + pad(cursor.getMonth() + 1) + "-" + pad(cursor.getDate());
      const tokens = (tokenMap[key] || 0) + (codexMap[key] || 0);
      const cost = (claudeCostMap[key] || 0) + (codexCostMap[key] || 0);
      if (tokens > maxVal) maxVal = tokens;
      result.push({ date: key, tokens, cost, col, row });
      cursor.setDate(cursor.getDate() + 1);
      if (row === 6) col++;
    }

    return { cells: result, weeks: col + 1, maxTokens: maxVal, monthMarkers: markers };
  }, [derivedData]);

  const textColor = getTextColor(isDark);

  const activeDays = useMemo(() => cells.filter((c) => c.tokens > 0).length, [cells]);
  const totalTokens = useMemo(() => cells.reduce((s, c) => s + c.tokens, 0), [cells]);

  const summary = useMemo(
    () => () => `${activeDays} active days, ${fmtNum(totalTokens)} total tokens. Peak day: ${fmtNum(maxTokens)} tokens.`,
    [activeDays, maxTokens, totalTokens],
  );

  // Use viewBox-based scaling: the SVG stretches to fill the container width
  // Cell size and gap are computed relative to the viewBox
  const CELL = 13;
  const GAP = 3;
  const STEP = CELL + GAP;
  const svgNativeW = LEFT_PAD + weeks * STEP + GAP + CELL;
  const svgNativeH = TOP_PAD + 7 * STEP + GAP + LEGEND_H + 4;

  return (
    <ChartCard
      title="Activity Calendar"
      badge="Both"
      badgeType="both"
      description="Daily token usage heatmap (GitHub-style)"
      summary={summary}
    >
      {(visible) =>
        visible ? (
          <div style={{ width: "100%", overflow: "hidden" }}>
            <svg
              width="100%"
              viewBox={`0 0 ${svgNativeW} ${svgNativeH}`}
              preserveAspectRatio="xMidYMid meet"
              style={{ display: "block" }}
            >
              {/* Weekday labels */}
              {WEEKDAY_LABELS.map((label, i) =>
                label ? (
                  <text
                    key={i}
                    x={LEFT_PAD - 6}
                    y={TOP_PAD + i * STEP + CELL * 0.8}
                    textAnchor="end"
                    fontSize={9}
                    fill={textColor}
                    fontFamily="inherit"
                  >
                    {label}
                  </text>
                ) : null,
              )}
              {/* Month labels */}
              {monthMarkers.map((m, i) => (
                <text
                  key={i}
                  x={LEFT_PAD + m.col * STEP}
                  y={TOP_PAD - 6}
                  fontSize={9}
                  fill={textColor}
                  fontFamily="inherit"
                >
                  {m.label}
                </text>
              ))}
              {/* Cells */}
              {cells.map((cell) => (
                <rect
                  key={cell.date}
                  x={LEFT_PAD + cell.col * STEP}
                  y={TOP_PAD + cell.row * STEP}
                  width={CELL}
                  height={CELL}
                  rx={2}
                  fill={getColor(cell.tokens, maxTokens, isDark)}
                  style={{ transition: "fill 0.2s" }}
                >
                  <title>
                    {cell.date}: {fmtNum(cell.tokens)} tokens{cell.cost > 0 ? ` ≈ ${fmtCost(cell.cost)}` : ""}
                  </title>
                </rect>
              ))}
              {/* Legend row */}
              {(() => {
                const legendY = TOP_PAD + 7 * STEP + GAP + 4;
                const legendStartX = svgNativeW - 5 * STEP - 30;
                return (
                  <>
                    <text
                      x={legendStartX}
                      y={legendY + CELL * 0.8}
                      fontSize={9}
                      fill={textColor}
                      fontFamily="inherit"
                    >
                      Less
                    </text>
                    {[0, 0.2, 0.5, 0.8, 1].map((ratio, i) => (
                      <rect
                        key={i}
                        x={legendStartX + 28 + i * STEP}
                        y={legendY}
                        width={CELL}
                        height={CELL}
                        rx={2}
                        fill={getColor(ratio * maxTokens, maxTokens, isDark)}
                      />
                    ))}
                    <text
                      x={legendStartX + 28 + 5 * STEP + 4}
                      y={legendY + CELL * 0.8}
                      fontSize={9}
                      fill={textColor}
                      fontFamily="inherit"
                    >
                      More
                    </text>
                  </>
                );
              })()}
            </svg>
          </div>
        ) : null
      }
    </ChartCard>
  );
}
