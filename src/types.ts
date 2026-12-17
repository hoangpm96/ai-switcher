export type ToolId = "claude" | "codex" | "cursor" | "opencode" | "antigravity";
export type UsageToolId = ToolId | "all";

export type AccountState = "idle" | "active" | "exhausted" | "needs-login";

export interface QuotaWindow {
  label: string;
  percentUsed: number | null;
  resetAt: string | null;
}

export interface RateLimitResetCredit {
  status: string;
  resetType?: string | null;
  grantedAt?: string | null;
  expiresAt?: string | null;
  redeemedAt?: string | null;
  title?: string | null;
}

export interface RateLimitResetCredits {
  availableCount: number;
  credits: RateLimitResetCredit[];
}

export interface QuotaInfo {
  fiveHour: QuotaWindow;
  weekly: QuotaWindow;
  /** Per-model quota detail (Antigravity). Absent for Claude/Codex. */
  models?: QuotaWindow[] | null;
  /**
   * Subscription plan label — Claude "Pro" / "Max 5x" / "Max 20x" / "Team Max 5x" (from the
   * stored credential, since the usage endpoint has no plan field), Codex "Plus" / "Pro",
   * Antigravity "Pro". Absent on a free plan or when the source omits it.
   */
  plan?: string | null;
  /** Codex usage-limit reset credits, including expiry rows when the detail endpoint is available. */
  rateLimitResetCredits?: RateLimitResetCredits | null;
  /**
   * Whether "Prime ngay" should be offered: true = can open a fresh 5h window now (window ended,
   * or — for Codex — the reset is rolling/unanchored). Absent/undefined = unknown (read error /
   * not loaded) → hide the button. Computed by the backend (provider-aware), not the UI.
   */
  primeAvailable?: boolean;
  /**
   * Set when the provider rate-limited the usage read (HTTP 429): when the app tries again. `error`
   * holds the message; the windows keep the last good numbers (if any) and `updatedAt` their age.
   */
  rateLimitedUntil?: string | null;
  updatedAt: string | null;
  error: string | null;
}

/** Saved position/size of the floating quota overlay (logical pixels, screen coordinates). */
export interface OverlayRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Settings of the always-on-top quota overlay window. */
export interface OverlaySettings {
  /** Overlay window shown (and restored on next app start). */
  enabled: boolean;
  /** `"<tool>:<accountId>"` rows to render. Empty = the account in use of each CLI. */
  accounts: string[];
  /** Opacity while the pointer is elsewhere, 0.15..1 — low enough to see through. */
  opacity: number;
  /** Opacity while the pointer is over the overlay, 0.15..1. */
  hoverOpacity: number;
  /** One line per account (weekly bar hidden). */
  compact: boolean;
  /** Clicks pass through to the app behind the overlay. */
  clickThrough: boolean;
  /** Footer line with CPU / RAM and the heaviest app. */
  showSystem: boolean;
  rect: OverlayRect;
}

/** One app's share of the machine (all its helper processes summed). */
export interface AppLoad {
  name: string;
  /** Bytes. */
  memory: number;
  /** 100 = one full core, so it can go past 100. */
  cpuPercent: number;
}

/** Machine load for the overlay footer. */
export interface SystemLoad {
  /** Whole machine, 0..100. */
  cpuPercent: number;
  cores: number;
  /** 1-minute load average — compare against `cores`. */
  loadOne: number;
  /** Bytes; "Memory Used" as Activity Monitor counts it. */
  memoryUsed: number;
  memoryTotal: number;
  swapUsed: number;
  topMemory: AppLoad | null;
  topCpu: AppLoad | null;
}

export interface ApiProvider {
  /** Gateway base URL, e.g. `https://your-gateway.com/v1`. */
  baseUrl: string;
  /** Gateway model id the account runs (one model per account). */
  model: string;
  /** Add `--dangerously-bypass-approvals-and-sandbox` to the launcher. */
  bypass: boolean;
}

export interface Account {
  id: string;
  toolId: ToolId;
  name: string;
  state: AccountState;
  fingerprint: string;
  createdAt: string;
  updatedAt: string;
  lastUsedAt: string | null;
  quota: QuotaInfo | null;
  /** Custom command to use the account (e.g. `claude-work`). null for Default (bare command). */
  launcherCommand: string | null;
  /** true for Machine default (~/.claude / ~/.codex) — read-only. */
  isDefault: boolean;
  /** Hidden accounts stay saved but are treated as not added until unhidden. */
  hidden?: boolean;
  /** Reserve-quota lock on the weekly window (absent = never configured). */
  weeklyLock?: WeeklyLock | null;
  /** Google avatar (Antigravity only) — shown instead of the fingerprint. */
  avatarUrl?: string | null;
  /** Present when the account runs through an external API/proxy gateway (no quota). */
  apiProvider?: ApiProvider | null;
}

export interface ToolStatus {
  id: ToolId;
  name: string;
  installed: boolean;
  activeAccountId: string | null;
  accounts: Account[];
}

export interface AppSnapshot {
  tools: ToolStatus[];
  disclaimerAccepted: boolean;
  autoSwitch: boolean;
  autoSwitchThreshold: number;
  autoSwitchSettings: Record<string, AutoSwitchSetting>;
  toolSetups: Record<string, ToolSetup>;
  apiGateway: ApiGatewaySnapshot;
}

export type ApiGatewayServerState = "stopped" | "running" | "errored";
export type ApiPoolAccountState = "available" | "exhausted" | "coolingDown" | "errored" | "excluded";
export type ApiRotationStrategy = "roundRobin" | "fillFirst";

export interface ApiGatewayKey {
  id: string;
  name: string;
  prefix: string;
  enabled: boolean;
  expiresAt?: string | null;
  createdAt: string;
}

/** A combo: a named, ordered list of member model names (9router-style). The provider/account is
 *  resolved at request time from the gateway's enabled accounts — a member is just a model id. */
export interface ApiGatewayCombo {
  id: string;
  /** The model id clients request. Unique. */
  name: string;
  /** Ordered member model names (order = fallback priority). */
  members: string[];
  /** Per-combo rotation strategy; null = use the gateway's global strategy. */
  strategy?: ApiRotationStrategy | null;
  enabled: boolean;
  createdAt: string;
  updatedAt: string;
}

/** A subscription account's participation in the gateway, with its live rotation state. */
export interface ApiGatewayAccount {
  toolId: ToolId;
  accountId: string;
  enabled: boolean;
  state: ApiPoolAccountState;
  cooldownUntil?: string | null;
  error?: string | null;
}

export interface ApiGatewayModelRegistry {
  toolId: ToolId;
  accountId: string;
  models: string[];
  updatedAt: string;
  error?: string | null;
}

export interface ApiGatewayConfig {
  bindHost: string;
  port: number;
  quotaThreshold: number;
  maxRetries: number;
  rotationStrategy: ApiRotationStrategy;
  keys: ApiGatewayKey[];
  combos: ApiGatewayCombo[];
  accounts: ApiGatewayAccount[];
  modelRegistry: ApiGatewayModelRegistry[];
  virtualClaudeEnabled: boolean;
  virtualCodexEnabled: boolean;
}

export interface ApiGatewayStatus {
  state: ApiGatewayServerState;
  baseUrl: string;
  error?: string | null;
}

export interface ApiGatewaySnapshot {
  config: ApiGatewayConfig;
  status: ApiGatewayStatus;
}

export interface ApiUsageReport {
  generatedAt: string;
  totalRequests: number;
  total: TokenBreakdown;
  rows: ApiUsageRow[];
}

export interface ApiUsageRow {
  comboName: string;
  keyId: string;
  accountId: string;
  toolId: ToolId;
  requests: number;
  tokens: TokenBreakdown;
  lastUsedAt: string;
}

export interface AutoSwitchSetting {
  enabled: boolean;
  threshold: number;
}

export type DetectionSource = "env" | "default" | "path" | "appManaged" | "manual" | "fallback";

export interface ToolSetup {
  binaryPath?: string | null;
  defaultConfigDir?: string | null;
  binarySource: DetectionSource;
  configSource: DetectionSource;
  validatedAt?: string | null;
  validationWarnings: string[];
}

export interface ValidationEvidence {
  label: string;
  found: boolean;
}

export interface ConfigCandidate {
  path: string;
  source: DetectionSource;
  score: number;
  valid: boolean;
  isAppManaged: boolean;
  evidence: ValidationEvidence[];
  warnings: string[];
}

export interface BinaryCandidate {
  path: string;
  resolvedPath?: string | null;
  source: DetectionSource;
  score: number;
  valid: boolean;
  isAppLauncher: boolean;
  evidence: ValidationEvidence[];
  warnings: string[];
}

export type ResolutionKind = "resolved" | "needsUserChoice" | "needsManualInput";

export interface DetectionResolution {
  kind: ResolutionKind;
  setup?: ToolSetup | null;
  reason: string;
}

export interface DetectionReport {
  toolId: ToolId;
  configCandidates: ConfigCandidate[];
  binaryCandidates: BinaryCandidate[];
  resolution: DetectionResolution;
}

export interface SetToolSetupInput {
  toolId: ToolId;
  binaryPath: string;
  defaultConfigDir: string;
}

export interface AddAccountInput {
  toolId: ToolId;
  name: string;
  mode: "import" | "login";
  /** Custom command name (required for Claude/Codex). */
  launcher?: string;
}

export interface AddApiAccountInput {
  toolId: ToolId;
  name: string;
  baseUrl: string;
  apiKey: string;
  model: string;
  launcher?: string;
  bypass: boolean;
}

export interface RenameAccountInput {
  toolId: ToolId;
  accountId: string;
  name: string;
}

export interface SwitchAccountInput {
  toolId: ToolId;
  accountId: string;
}

export interface SetLauncherInput {
  toolId: ToolId;
  accountId: string;
  name: string;
}

export interface WeeklyLock {
  /** Auto-lock armed. Unlocking by hand turns it off. */
  enabled: boolean;
  /** Weekly % used at which the account locks. */
  threshold: number;
  /** Currently locked: no command, can't be used until unlocked or the week resets. */
  locked: boolean;
}

export interface SetWeeklyLockInput {
  toolId: ToolId;
  accountId: string;
  enabled: boolean;
  threshold: number;
}

export interface SetAccountHiddenInput {
  toolId: ToolId;
  accountId: string;
  hidden: boolean;
}

export interface PrimeNowInput {
  toolId: ToolId;
  accountId: string;
}

export interface PrimeNowResult {
  /**
   * "success" = new window opened; "info" = nothing wrong, no new window yet; "error" = failure;
   * "pending" = the prime is running in the background — the final result arrives via the
   * `prime-now-done` event.
   */
  kind: "success" | "info" | "error" | "pending";
  message: string;
}

/** Payload of the `prime-now-done` event: the final result of a backgrounded manual prime. */
export interface PrimeNowDone {
  accountId: string;
  kind: "success" | "info" | "error";
  message: string;
}

/** A leftover profile directory from a deleted account, surfaced by "Clean up old account data". */
export interface OrphanAccountDir {
  toolId: ToolId;
  id: string;
  path: string;
  sizeBytes: number;
  sizeLabel: string;
  /** True when the dir was modified recently — likely a live CLI session is using it. */
  inUse: boolean;
}

export interface StartApiGatewayInput {
  bindHost: string;
  port: number;
  quotaThreshold: number;
  rotationStrategy: ApiRotationStrategy;
}

export interface CreateApiGatewayKeyInput {
  name: string;
  expiresAt?: string | null;
}

export interface CreateApiGatewayKeyResult {
  snapshot: AppSnapshot;
  secret: string;
}

export interface SaveApiGatewayComboInput {
  id?: string | null;
  name: string;
  members: string[];
  strategy?: ApiRotationStrategy | null;
}

export interface DeleteApiGatewayComboInput {
  comboId: string;
}

export interface SetApiGatewayAccountInput {
  toolId: ToolId;
  accountId: string;
  enabled: boolean;
}

export interface CreateVirtualApiAccountInput {
  toolId: ToolId;
  /** Combo (model id) to bind. Omit to use the first enabled combo. */
  model?: string | null;
}

// --- Token usage tracking (Usage tab) ---

export interface TokenBreakdown {
  input: number;
  output: number;
  cacheRead: number;
  cacheCreation: number;
}

export interface DayUsage {
  date: string;
  tokens: TokenBreakdown;
  costUsd: number | null;
}

export interface ModelUsage {
  model: string;
  tokens: TokenBreakdown;
  costUsd: number | null;
}

export interface SessionUsage {
  id: string;
  date: string;
  model: string;
  tokens: TokenBreakdown;
  costUsd: number | null;
}

export interface ProjectUsage {
  path: string;
  tokens: TokenBreakdown;
  costUsd: number | null;
  sessionCount: number;
  lastActive: string;
  daily: DayUsage[];
  byModel: ModelUsage[];
  sessions: SessionUsage[];
}

export interface ToolUsage {
  toolId: UsageToolId;
  displayName: string;
  /** true = numbers are an estimate (Claude's JSONL undercounts tokens). */
  estimate: boolean;
  total: TokenBreakdown;
  totalCostUsd: number | null;
  today: TokenBreakdown;
  todayCostUsd: number | null;
  daily: DayUsage[];
  byModel: ModelUsage[];
  sessions: SessionUsage[];
  projects: ProjectUsage[];
  /** Models with tokens but no price in the LiteLLM cache. Non-empty = every cost above is a
   *  LOWER BOUND, so the UI must not present it as the full amount. */
  unpricedModels: string[];
  /** Claude only: usage split per Claude organization (subscription login), incl. removed
   *  accounts and one `orgUuid === ""` row for usage that can't be attributed. [] for other tools. */
  accounts: AccountUsage[];
}

export interface AccountUsage {
  /** "" = usage logged before the CLI recorded which account ran it. */
  orgUuid: string;
  /** Account email when known, else org name, else short uuid. */
  label: string;
  accountNames: string[];
  /** No account currently in the app maps to this org. */
  removed: boolean;
  tokens: TokenBreakdown;
  costUsd: number | null;
  sessionCount: number;
  lastActive: string;
  daily: DayUsage[];
  byModel: ModelUsage[];
  sessions: SessionUsage[];
  /** This account's usage per working directory (same shape as ToolUsage.projects). */
  projects: ProjectUsage[];
}

export interface UsageReport {
  tools: ToolUsage[];
  generatedAt: string;
  /** "live" | "cached" | "unavailable" */
  priceStatus: string;
  priceUpdatedAt: string | null;
}

/** A running Codex CLI install (mirrors `codex_install::InstallProgress` in Rust). */
export interface CodexInstallProgress {
  phase: "preparing" | "downloading" | "installing";
  version: string | null;
  /** Bytes downloaded so far. */
  downloaded: number;
}

/** In-app update (mirrors `updater::UpdateState` in Rust). */
export type UpdatePhase = "idle" | "available" | "downloading" | "installing";

export interface UpdateInfo {
  version: string;
  /** JSON list of `{ en, vi }` lines (release-notes.json); older/other servers may send plain text. */
  notes?: string | null;
  date?: string | null;
}

export interface UpdateState {
  current: string;
  phase: UpdatePhase;
  info: UpdateInfo | null;
  downloaded: number;
  total: number | null;
  checking: boolean;
  checkedAt: string | null;
  error: string | null;
  /** Set once after the app was reopened by an update, until `updateSeen`. */
  justUpdated: UpdateInfo | null;
}
