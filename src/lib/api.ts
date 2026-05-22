// Thin wrappers around the Tauri commands defined in src-tauri/src/commands.rs.

import { invoke } from "@tauri-apps/api/core";
import type { Dashboard, BridgeStatus, UsageReport, AuthStatus } from "./types";

export function getDashboard(): Promise<Dashboard> {
  return invoke<Dashboard>("get_dashboard");
}

export function getUsage(): Promise<UsageReport> {
  return invoke<UsageReport>("get_usage");
}

export function getAuthStatus(): Promise<AuthStatus> {
  return invoke<AuthStatus>("get_auth_status");
}

export function saveAuthToken(token: string): Promise<void> {
  return invoke<void>("save_auth_token", { token });
}

export function getBridgeStatus(): Promise<BridgeStatus> {
  return invoke<BridgeStatus>("get_bridge_status");
}

export function enableBridge(): Promise<void> {
  return invoke<void>("enable_bridge");
}

export function disableBridge(): Promise<void> {
  return invoke<void>("disable_bridge");
}
