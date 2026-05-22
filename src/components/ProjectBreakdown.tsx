import { useState } from "react";
import type { ProjectStat } from "../lib/types";
import { fmtCost, fmtTokens } from "../lib/format";

function sessionTokens(input: number, output: number, write: number, read: number): number {
  return input + output + write + read;
}

interface ProjectBreakdownProps {
  projects: ProjectStat[];
}

export function ProjectBreakdown({ projects }: ProjectBreakdownProps) {
  const [openPath, setOpenPath] = useState<string | null>(null);

  return (
    <section className="card projects-card">
      <div className="card-head">
        <h2>Projects &amp; sessions</h2>
      </div>

      {projects.length === 0 && (
        <p className="muted">No session cost data found in metrics/costs.jsonl.</p>
      )}

      <div className="proj-list">
        {projects.map((project) => {
          const isOpen = openPath === project.path;
          return (
            <div key={project.path} className="proj">
              <button
                className="proj-row"
                onClick={() => setOpenPath(isOpen ? null : project.path)}
              >
                <span className="proj-name">
                  {isOpen ? "▾" : "▸"} {project.name}
                </span>
                <span className="proj-meta">
                  {project.sessions.length} sessions · {fmtTokens(project.total_tokens)} ·{" "}
                  {fmtCost(project.total_cost_usd)}
                </span>
              </button>

              {isOpen && (
                <table className="sessions">
                  <thead>
                    <tr>
                      <th>When</th>
                      <th>Model</th>
                      <th>Tokens</th>
                      <th>Cost</th>
                    </tr>
                  </thead>
                  <tbody>
                    {project.sessions.map((session, index) => (
                      <tr key={`${session.session_id}-${index}`}>
                        <td>{new Date(session.timestamp).toLocaleString()}</td>
                        <td>{session.model || "—"}</td>
                        <td>
                          {fmtTokens(
                            sessionTokens(
                              session.input_tokens,
                              session.output_tokens,
                              session.cache_write_tokens,
                              session.cache_read_tokens,
                            ),
                          )}
                        </td>
                        <td>{fmtCost(session.cost_usd)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          );
        })}
      </div>
    </section>
  );
}
