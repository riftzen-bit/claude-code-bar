// Mirrors the serializable structs in src-tauri/src/model.rs and commands.rs.

export interface WindowInfo {
  used_percentage: number | null;
  resets_at: number | null;
  tokens: number;
  events: number;
}

export interface LiveStatus {
  source: "live" | "estimate";
  captured_at: number | null;
  plan_tier: string | null;
  five_hour: WindowInfo;
  seven_day: WindowInfo;
}

export interface TokenBucket {
  label: string;
  start: number;
  input: number;
  output: number;
  cache_creation: number;
  cache_read: number;
}

export interface TokenSeries {
  hourly: TokenBucket[];
  daily: TokenBucket[];
}

export interface SessionStat {
  session_id: string;
  timestamp: string;
  model: string;
  input_tokens: number;
  output_tokens: number;
  cache_write_tokens: number;
  cache_read_tokens: number;
  cost_usd: number;
}

export interface ProjectStat {
  name: string;
  path: string;
  sessions: SessionStat[];
  total_tokens: number;
  total_cost_usd: number;
}

export interface CostDay {
  date: string;
  cost_usd: number;
}

export interface CostSummary {
  today_usd: number;
  week_usd: number;
  total_usd: number;
  by_day: CostDay[];
  input_tokens: number;
  output_tokens: number;
  cache_write_tokens: number;
  cache_read_tokens: number;
}

export interface UsageWindow {
  label: string;
  utilization: number;
  resets_at: number | null;
}

export interface UsageReport {
  windows: UsageWindow[];
  fetched_at: number;
}

export interface Plan {
  label: string;
  monthly_usd: number | null;
  detected: boolean;
}

export interface Dashboard {
  live: LiveStatus;
  plan: Plan;
  token_series: TokenSeries;
  projects: ProjectStat[];
  cost: CostSummary;
  generated_at: number;
}

export interface BridgeStatus {
  enabled: boolean;
  exe: string;
}

export interface AuthStatus {
  configured: boolean;
}
