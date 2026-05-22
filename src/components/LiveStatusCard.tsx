import { useEffect, useState } from "react";
import type { LiveStatus, WindowInfo } from "../lib/types";
import { fmtTokens, resetIn, timeAgo } from "../lib/format";

const FIVE_HOUR_ACCENT = "#ff9e2c";
const SEVEN_DAY_ACCENT = "#67d3ab";

/** Re-render once per second so reset countdowns tick in real time. */
function useSecondTick() {
  const [, setTick] = useState(0);
  useEffect(() => {
    const id = setInterval(() => setTick((value) => value + 1), 1000);
    return () => clearInterval(id);
  }, []);
}

interface WindowRowProps {
  title: string;
  accent: string;
  info: WindowInfo;
  isLive: boolean;
}

function WindowRow({ title, accent, info, isLive }: WindowRowProps) {
  const pct = info.used_percentage;
  const showQuota = isLive && pct != null;

  return (
    <div className="window-row">
      <div className="window-head">
        <span className="window-title" style={{ color: accent }}>
          {title}
        </span>
        {info.resets_at != null && (
          <span className="window-reset">resets in {resetIn(info.resets_at)}</span>
        )}
      </div>

      {showQuota ? (
        <>
          <div className="window-metric">
            <span className="big" style={{ color: accent }}>
              {Math.round(pct)}%
            </span>
            <span className="unit">of quota used</span>
          </div>
          <div className="bar">
            <div
              className="bar-fill"
              style={{ width: `${Math.min(pct, 100)}%`, background: accent }}
            />
          </div>
          <div className="window-foot">
            {fmtTokens(info.tokens)} tokens · {info.events} messages this window
          </div>
        </>
      ) : (
        <>
          <div className="window-metric">
            <span className="big">{fmtTokens(info.tokens)}</span>
            <span className="unit">tokens</span>
          </div>
          <div className="window-foot">
            {info.events} messages this window
            {pct != null && (
              <span className="muted"> · last quota reading {Math.round(pct)}%</span>
            )}
          </div>
        </>
      )}
    </div>
  );
}

interface LiveStatusCardProps {
  live: LiveStatus;
}

export function LiveStatusCard({ live }: LiveStatusCardProps) {
  useSecondTick();
  const isLive = live.source === "live";

  return (
    <section className="card live-card">
      <div className="card-head">
        <h2>Live status</h2>
        <span className={`pill ${isLive ? "pill-live" : ""}`}>
          {isLive ? "● live quota" : "○ token estimate"}
        </span>
      </div>

      <div className="live-windows">
        <WindowRow
          title="5-hour window"
          accent={FIVE_HOUR_ACCENT}
          info={live.five_hour}
          isLive={isLive}
        />
        <WindowRow
          title="7-day window"
          accent={SEVEN_DAY_ACCENT}
          info={live.seven_day}
          isLive={isLive}
        />
      </div>

      {!isLive && (
        <p className="hint">
          Showing token estimates from transcripts (rolling 5h / 7d windows).
          Enable live quota tracking in Settings for the exact percentages Claude
          Code reports.
          {live.captured_at != null && (
            <> Last live reading: {timeAgo(live.captured_at)}.</>
          )}
        </p>
      )}
    </section>
  );
}
