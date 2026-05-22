// Display formatting — fmtTokens / fmtDuration ported from statusline.js.

export function fmtTokens(n: number): string {
  if (n >= 1_000_000) {
    const value = n / 1_000_000;
    return n % 1_000_000 === 0 ? `${value}M` : `${value.toFixed(1)}M`;
  }
  if (n >= 1000) return `${Math.round(n / 1000)}k`;
  return String(n);
}

export function fmtDuration(seconds: number): string {
  if (seconds <= 0) return "soon";
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (days > 0) return `${days}d${hours}h`;
  if (hours > 0) return `${hours}h${minutes}m`;
  return `${minutes}m`;
}

export function resetIn(resetsAt: number | null): string {
  if (!resetsAt) return "?";
  return fmtDuration(resetsAt - Math.floor(Date.now() / 1000));
}

export function fmtCost(usd: number): string {
  return `$${usd.toFixed(2)}`;
}

export function timeAgo(unixSeconds: number): string {
  const diff = Math.floor(Date.now() / 1000) - unixSeconds;
  if (diff < 60) return "just now";
  return `${fmtDuration(diff)} ago`;
}
