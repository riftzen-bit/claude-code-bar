import { useState } from "react";
import {
  Bar,
  BarChart,
  CartesianGrid,
  Legend,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import type { TokenSeries } from "../lib/types";
import { fmtTokens } from "../lib/format";

const AXIS_COLOR = "#968b7a";

const TOOLTIP_STYLE = {
  background: "#1b1712",
  border: "1px solid #463d2e",
  borderRadius: 2,
  fontSize: 11,
  fontFamily: '"IBM Plex Mono", monospace',
  color: "#ece4d6",
  boxShadow: "0 8px 24px rgba(0,0,0,0.6)",
};

type ChartView = "hourly" | "daily";

interface TokenChartProps {
  series: TokenSeries;
}

export function TokenChart({ series }: TokenChartProps) {
  const [view, setView] = useState<ChartView>("hourly");
  const data = view === "hourly" ? series.hourly : series.daily;

  return (
    <section className="card chart-card">
      <div className="card-head">
        <h2>Token usage</h2>
        <div className="toggle">
          <button
            className={view === "hourly" ? "on" : ""}
            onClick={() => setView("hourly")}
          >
            Last 24h
          </button>
          <button
            className={view === "daily" ? "on" : ""}
            onClick={() => setView("daily")}
          >
            Last 14d
          </button>
        </div>
      </div>

      <ResponsiveContainer width="100%" height={260}>
        <BarChart data={data} margin={{ top: 8, right: 8, bottom: 0, left: 8 }}>
          <CartesianGrid stroke="#322b21" vertical={false} />
          <XAxis dataKey="label" stroke={AXIS_COLOR} fontSize={10} tickLine={false} />
          <YAxis
            stroke={AXIS_COLOR}
            fontSize={10}
            tickLine={false}
            width={48}
            tickFormatter={(value) => fmtTokens(value as number)}
          />
          <Tooltip
            contentStyle={TOOLTIP_STYLE}
            labelStyle={{ color: "#ece4d6", fontWeight: 600 }}
            cursor={{ fill: "rgba(255,158,44,0.07)" }}
            formatter={(value, name) => [fmtTokens(value as number), name]}
          />
          <Legend wrapperStyle={{ fontSize: 11, fontFamily: '"IBM Plex Mono", monospace' }} />
          <Bar dataKey="input" stackId="tokens" fill="#67d3ab" name="Input" />
          <Bar dataKey="output" stackId="tokens" fill="#ff9e2c" name="Output" />
          <Bar
            dataKey="cache_creation"
            stackId="tokens"
            fill="#b9762a"
            name="Cache write"
          />
          <Bar
            dataKey="cache_read"
            stackId="tokens"
            fill="#5d5446"
            name="Cache read"
          />
        </BarChart>
      </ResponsiveContainer>
    </section>
  );
}
