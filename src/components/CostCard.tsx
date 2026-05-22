import {
  Bar,
  BarChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
} from "recharts";
import type { CostSummary, Plan } from "../lib/types";
import { fmtCost, fmtTokens } from "../lib/format";

const TOOLTIP_STYLE = {
  background: "#1b1712",
  border: "1px solid #463d2e",
  borderRadius: 2,
  fontSize: 11,
  fontFamily: '"IBM Plex Mono", monospace',
  color: "#ece4d6",
  boxShadow: "0 8px 24px rgba(0,0,0,0.6)",
};

interface StatProps {
  label: string;
  value: string;
}

function Stat({ label, value }: StatProps) {
  return (
    <div className="stat">
      <span className="stat-label">{label}</span>
      <span className="stat-value">{value}</span>
    </div>
  );
}

interface CostCardProps {
  cost: CostSummary;
  plan: Plan;
}

export function CostCard({ cost, plan }: CostCardProps) {
  return (
    <section className="card cost-card">
      <div className="card-head">
        <h2>Cost</h2>
        {plan.detected && <span className="pill">{plan.label}</span>}
      </div>

      {plan.monthly_usd != null && (
        <div className="plan-cost">
          <span className="plan-cost-label">
            You pay · {plan.label} subscription
          </span>
          <span className="plan-cost-value">
            {fmtCost(plan.monthly_usd)}
            <span className="per">/mo</span>
          </span>
        </div>
      )}

      <p className="card-note">
        Below — API pay-as-you-go equivalent: what this usage would cost on the
        metered API. It is not money you pay on a subscription.
      </p>

      <div className="stat-row">
        <Stat label="Today" value={fmtCost(cost.today_usd)} />
        <Stat label="Last 7 days" value={fmtCost(cost.week_usd)} />
        <Stat label="All time" value={fmtCost(cost.total_usd)} />
      </div>

      <ResponsiveContainer width="100%" height={150}>
        <BarChart data={cost.by_day} margin={{ top: 8, right: 8, bottom: 0, left: 8 }}>
          <CartesianGrid stroke="#322b21" vertical={false} />
          <XAxis
            dataKey="date"
            stroke="#968b7a"
            fontSize={10}
            tickLine={false}
            tickFormatter={(value) => String(value).slice(5)}
          />
          <Tooltip
            contentStyle={TOOLTIP_STYLE}
            labelStyle={{ color: "#ece4d6", fontWeight: 600 }}
            cursor={{ fill: "rgba(255,158,44,0.07)" }}
            formatter={(value) => [fmtCost(value as number), "Cost"]}
          />
          <Bar dataKey="cost_usd" fill="#ff9e2c" name="Cost" />
        </BarChart>
      </ResponsiveContainer>

      <div className="token-breakdown">
        <span>Input {fmtTokens(cost.input_tokens)}</span>
        <span>Output {fmtTokens(cost.output_tokens)}</span>
        <span>Cache write {fmtTokens(cost.cache_write_tokens)}</span>
        <span>Cache read {fmtTokens(cost.cache_read_tokens)}</span>
      </div>
    </section>
  );
}
