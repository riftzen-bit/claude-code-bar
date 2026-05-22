import { useCallback, useEffect, useState } from "react";
import { getAuthStatus, getBridgeStatus, getDashboard, getUsage } from "./lib/api";
import type { BridgeStatus, Dashboard, UsageReport } from "./lib/types";
import { timeAgo } from "./lib/format";
import { WelcomeModal } from "./components/WelcomeModal";
import { LiveStatusCard } from "./components/LiveStatusCard";
import { UsageCard } from "./components/UsageCard";
import { TokenChart } from "./components/TokenChart";
import { CostCard } from "./components/CostCard";
import { ProjectBreakdown } from "./components/ProjectBreakdown";
import { SettingsPanel } from "./components/SettingsPanel";
import "./styles.css";

const REFRESH_MS = 60_000;

function App() {
  const [dashboard, setDashboard] = useState<Dashboard | null>(null);
  const [bridge, setBridge] = useState<BridgeStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [usage, setUsage] = useState<UsageReport | null>(null);
  const [usageError, setUsageError] = useState<string | null>(null);
  const [authed, setAuthed] = useState<boolean | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const [nextDashboard, nextBridge] = await Promise.all([
        getDashboard(),
        getBridgeStatus(),
      ]);
      setDashboard(nextDashboard);
      setBridge(nextBridge);
      setError(null);
    } catch (caught) {
      setError(typeof caught === "string" ? caught : String(caught));
    } finally {
      setLoading(false);
    }

    // The live /usage call can fail independently (expired login, offline)
    // without blanking the rest of the dashboard.
    try {
      setUsage(await getUsage());
      setUsageError(null);
    } catch (caught) {
      setUsageError(typeof caught === "string" ? caught : String(caught));
    }
  }, []);

  useEffect(() => {
    getAuthStatus()
      .then((status) => setAuthed(status.configured))
      .catch(() => setAuthed(false));
  }, []);

  useEffect(() => {
    if (authed !== true) return;
    refresh();
    const timer = setInterval(refresh, REFRESH_MS);
    return () => clearInterval(timer);
  }, [authed, refresh]);

  if (authed === null) {
    return (
      <main className="app">
        <div className="loading">Starting…</div>
      </main>
    );
  }

  if (!authed) {
    return <WelcomeModal onConnected={() => setAuthed(true)} />;
  }

  return (
    <main className="app">
      <header className="app-header">
        <div>
          <h1>Bar</h1>
          <span className="subtitle">Claude Code usage tracker</span>
        </div>
        <div className="header-meta">
          {dashboard?.plan.detected && (
            <span className="badge">{dashboard.plan.label}</span>
          )}
          {dashboard && (
            <span className="updated">updated {timeAgo(dashboard.generated_at)}</span>
          )}
          <button className="refresh-btn" onClick={refresh} disabled={loading}>
            {loading ? "Refreshing…" : "Refresh"}
          </button>
        </div>
      </header>

      {error && <div className="error-banner">⚠ {error}</div>}

      {dashboard && (
        <div className="grid">
          <LiveStatusCard live={dashboard.live} />
          <UsageCard report={usage} error={usageError} />
          <TokenChart series={dashboard.token_series} />
          <CostCard cost={dashboard.cost} plan={dashboard.plan} />
          <ProjectBreakdown projects={dashboard.projects} />
          <SettingsPanel bridge={bridge} onChanged={refresh} />
        </div>
      )}

      {!dashboard && !error && <div className="loading">Loading usage data…</div>}
    </main>
  );
}

export default App;
