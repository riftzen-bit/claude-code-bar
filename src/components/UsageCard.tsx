import { useEffect, useState } from "react";
import type { UsageReport } from "../lib/types";
import { resetIn } from "../lib/format";

/** Quota windows turn amber as they fill and red when nearly exhausted. */
function accentFor(utilization: number): string {
  if (utilization >= 85) return "#ff5d4a";
  if (utilization >= 60) return "#ff9e2c";
  return "#67d3ab";
}

interface UsageCardProps {
  report: UsageReport | null;
  error: string | null;
}

export function UsageCard({ report, error }: UsageCardProps) {
  // Re-render each second so the reset countdowns stay accurate.
  const [, setTick] = useState(0);
  useEffect(() => {
    const id = setInterval(() => setTick((value) => value + 1), 1000);
    return () => clearInterval(id);
  }, []);

  const hasWindows = report != null && report.windows.length > 0;

  return (
    <section className="card usage-card">
      <div className="card-head">
        <h2>Claude /usage</h2>
        <span className={`pill ${error ? "" : "pill-live"}`}>
          {error ? "○ unavailable" : "● from /usage API"}
        </span>
      </div>

      {error && <div className="usage-error">⚠ {error}</div>}

      {hasWindows && (
        <div className="usage-windows">
          {report!.windows.map((window) => {
            const accent = accentFor(window.utilization);
            return (
              <div className="window-row" key={window.label}>
                <div className="window-head">
                  <span className="window-title" style={{ color: accent }}>
                    {window.label}
                  </span>
                  {window.resets_at != null && (
                    <span className="window-reset">
                      resets in {resetIn(window.resets_at)}
                    </span>
                  )}
                </div>
                <div className="window-metric">
                  <span className="big" style={{ color: accent }}>
                    {Math.round(window.utilization)}%
                  </span>
                  <span className="unit">of quota used</span>
                </div>
                <div className="bar">
                  <div
                    className="bar-fill"
                    style={{
                      width: `${Math.min(window.utilization, 100)}%`,
                      background: accent,
                    }}
                  />
                </div>
              </div>
            );
          })}
        </div>
      )}

      {report != null && report.windows.length === 0 && !error && (
        <div className="usage-error">
          No quota windows reported for this account.
        </div>
      )}

      {report == null && !error && (
        <div className="usage-error">Loading live /usage…</div>
      )}
    </section>
  );
}
