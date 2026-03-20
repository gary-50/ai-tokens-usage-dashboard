export function fmtNum(n: number): string {
  if (n >= 1e9) return (n / 1e9).toFixed(2) + "B";
  if (n >= 1e6) return (n / 1e6).toFixed(1) + "M";
  if (n >= 1e3) return (n / 1e3).toFixed(1) + "K";
  return String(n);
}

export function fmtCost(n: number): string {
  if (n >= 1e6) return "$" + (n / 1e6).toFixed(1) + "M";
  if (n >= 1e4) return "$" + (n / 1e3).toFixed(1) + "K";
  if (n >= 1e3) return "$" + (n / 1e3).toFixed(2) + "K";
  if (n >= 100) return "$" + n.toFixed(0);
  if (n >= 0.01) return "$" + n.toFixed(2);
  if (n > 0) return "<$0.01";
  return "$0";
}

export function fmtCostExact(n: number): string {
  const s = n.toFixed(2);
  const [int, dec] = s.split(".");
  const intFormatted = int.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  return intFormatted + "." + dec;
}

const exactFormatter = new Intl.NumberFormat("en-US");
export function fmtExact(n: number): string {
  if (!Number.isFinite(n)) return "0";
  return exactFormatter.format(Math.round(n));
}

export function fmtTokenDetail(n: number): string {
  const value = Number(n);
  if (!Number.isFinite(value)) return "0 tokens";
  const rounded = Math.round(value);
  const compact = fmtNum(rounded);
  return compact === String(rounded)
    ? fmtExact(rounded) + " tokens"
    : fmtExact(rounded) + " tokens (" + compact + ")";
}

export function fmtTokenTooltip(label: string, value: number): string {
  return (label ? label + ": " : "") + fmtTokenDetail(value);
}

export function fmtTokenTick(value: number): string {
  return fmtNum(Number(value));
}

export function fmtTokenWithCost(label: string, tokens: number, costPerToken: number): string {
  const base = fmtTokenTooltip(label, tokens);
  if (!costPerToken || tokens <= 0) return base;
  const cost = tokens * costPerToken;
  return base + "  \u2248 " + fmtCost(cost);
}

export function fmtTokenWithTotalCost(label: string, tokens: number, cost: number): string {
  const base = fmtTokenTooltip(label, tokens);
  if (!cost || tokens <= 0) return base;
  return base + "  \u2248 " + fmtCost(cost);
}

export function parseYmd(s: string): Date | null {
  if (!s || typeof s !== "string") return null;
  const parts = s.split("-").map((p) => parseInt(p, 10));
  if (parts.length !== 3 || parts.some((n) => !Number.isFinite(n))) return null;
  return new Date(parts[0], parts[1] - 1, parts[2]);
}

export function ymdLocal(d: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return d.getFullYear() + "-" + pad(d.getMonth() + 1) + "-" + pad(d.getDate());
}
