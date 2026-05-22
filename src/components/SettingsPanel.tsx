import { useState } from "react";
import type { BridgeStatus } from "../lib/types";
import { disableBridge, enableBridge } from "../lib/api";

interface SettingsPanelProps {
  bridge: BridgeStatus | null;
  onChanged: () => void;
}

export function SettingsPanel({ bridge, onChanged }: SettingsPanelProps) {
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  async function toggle() {
    if (!bridge) return;
    setBusy(true);
    setMessage(null);
    try {
      if (bridge.enabled) {
        await disableBridge();
        setMessage("Live quota tracking disabled. Your previous statusline was restored.");
      } else {
        await enableBridge();
        setMessage(
          "Enabled. Open a new Claude Code session — quota data will appear here within a minute.",
        );
      }
      onChanged();
    } catch (error) {
      setMessage(typeof error === "string" ? error : String(error));
    } finally {
      setBusy(false);
    }
  }

  const enabled = bridge?.enabled ?? false;

  return (
    <section className="card settings-card">
      <div className="card-head">
        <h2>Settings</h2>
      </div>

      <div className="setting">
        <div className="setting-text">
          <strong>Live quota tracking</strong>
          <p className="muted">
            Patches <code>~/.claude/settings.json</code> so Claude Code runs Bar as its
            statusline command, capturing the exact 5h / 7d quota percentages. A backup is
            saved as <code>settings.json.bak</code> and the change is fully reversible.
          </p>
        </div>
        <button
          className={`toggle-btn ${enabled ? "on" : ""}`}
          onClick={toggle}
          disabled={busy || !bridge}
        >
          {busy ? "…" : enabled ? "Enabled" : "Enable"}
        </button>
      </div>

      {message && <p className="hint">{message}</p>}
    </section>
  );
}
