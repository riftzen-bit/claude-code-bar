import { useState } from "react";
import { saveAuthToken } from "../lib/api";

interface WelcomeModalProps {
  onConnected: () => void;
}

/** First-run gate: collects the `claude setup-token` token and verifies it. */
export function WelcomeModal({ onConnected }: WelcomeModalProps) {
  const [token, setToken] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function connect() {
    if (busy || !token.trim()) return;
    setBusy(true);
    setError(null);
    try {
      await saveAuthToken(token);
      onConnected();
    } catch (caught) {
      setError(typeof caught === "string" ? caught : String(caught));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="modal-scrim">
      <section className="modal">
        <div className="modal-mark">● BAR</div>
        <h1 className="modal-title">Connect your Claude account</h1>
        <p className="modal-text">
          Bar reads your live quota and usage straight from Claude. Authorise it
          once — open a terminal and run:
        </p>
        <div className="modal-cmd">claude setup-token</div>
        <p className="modal-text">
          Paste the token it prints below. It is stored only on this machine, in{" "}
          <code>~/.claude/usage-tracker/auth.json</code>.
        </p>
        <input
          className="modal-input"
          type="password"
          spellCheck={false}
          placeholder="paste token here"
          value={token}
          onChange={(event) => setToken(event.target.value)}
          onKeyDown={(event) => event.key === "Enter" && connect()}
          autoFocus
        />
        {error && <div className="modal-error">⚠ {error}</div>}
        <button
          className="modal-btn"
          onClick={connect}
          disabled={busy || !token.trim()}
        >
          {busy ? "Verifying…" : "Connect"}
        </button>
      </section>
    </div>
  );
}
