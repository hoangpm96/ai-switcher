# Changelog

All notable changes to **AI Account Switcher** are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.15.0] - 2026-12-17

### Added

- **Install Codex from the app.** While this Mac has no `codex` command, the Codex tab shows an
  "Install Codex" button. It runs OpenAI's official installer (about 170 MB, no Node.js or admin
  password), shows how much has been downloaded, and sets the CLI paths so "Add account" works right
  away. Commands of Codex accounts you already had are pointed at the new install. Codex always goes
  into `~/.codex` and `~/.local/bin`, never into an account's profile, so deleting an account can't
  remove it. The installer adds `~/.local/bin` to PATH in your login profile if it is missing.

## [0.14.0] - 2026-11-30

### Added

- **Quota from the Claude Code sessions you already have open** (Settings → Quota Claude, off by
  default). Each `claude` session saves the 5-hour / weekly numbers it already holds after every
  answer, and the app reads that file instead of calling Anthropic's usage endpoint — an account in
  use updates almost immediately and keeps its numbers while the endpoint answers HTTP 429. Turning
  it on adds a `statusLine` command to Claude Code's shared `settings.json`; a statusline you
  already have keeps showing, and turning it off puts the file back as it was. Applies to sessions
  opened after it is turned on; API/proxy accounts are not affected.

### Changed

- **Far fewer calls to Anthropic's usage endpoint.** The account in use is read about every 5
  minutes; other accounts whose numbers are not moving slow down to every 10, then 20 minutes, and
  speed up again as soon as they change. Bringing the window to the front no longer triggers a
  read for every account. The refresh buttons still read right away (60-second cache).
- **An expired login no longer costs a request.** The app knows from the stored token that it has
  expired and says "Token đăng nhập hết hạn lúc …" instead of sending a request that could only
  come back `HTTP 401`. Run `claude` on that account and the numbers return by themselves.
- **Repeated HTTP 429 waits longer each time** — 5, 10, 20 minutes, up to an hour — also when the
  server says to retry at once. A login refused while its token looks valid (revoked, or OAuth
  turned off by the organisation) is not retried automatically for 30 minutes.

## [0.13.2] - 2026-11-18

### Changed

- Version number only — the app is the same as 0.13.1. The `v0.13.0` and `v0.13.1` tags never
  reached GitHub, so this is the version tagged there. Not published to the store: installed apps
  stay on 0.13.1 (it has no entry in `release-notes.json`, so `npm run publish-release` refuses it).

## [0.13.1] - 2026-11-17

### Fixed

- **"Update & restart" failed with "Read-only file system (os error 30)"** when macOS ran the app
  from its read-only "translocated" copy — which it does for a downloaded app that was not dragged
  to Applications in Finder (copied another way, or opened straight from the disk image). The update
  now replaces the copy the app was actually opened from and reopens it. When the app runs from the
  mounted disk image itself, the card says to drag it to Applications first, before downloading.

## [0.13.0] - 2026-11-17

### Added

- **The app updates itself.** A little after it starts, and then every few hours, the app asks
  store.xbirds.org whether a newer version is out. When one is, a card in the sidebar shows what's
  new with an "Update & restart" button: the app downloads the new version, checks that it was
  signed with the release key, replaces itself and reopens, then says which version it is on now.
  Settings → Updates shows the running version and has a "Check for updates" button. This version
  has to be installed by hand once (from store.xbirds.org/ai-account-switcher); every version after
  it arrives this way.

### Changed

- **A failed quota read keeps the last known numbers.** When reading an account's quota fails for
  any reason — an expired token (HTTP 401/403), a network error, Antigravity's IDE being closed —
  the card and the overlay keep showing the last numbers that were read, dimmed, with the error and
  the time those numbers are from ("số liệu lúc …"), instead of only the red error. Before, only a
  rate limit (HTTP 429) kept them. A window whose reset time has passed is dropped, since its
  percentage no longer applies. The tray menu marks such numbers with `~`. Auto-switch, the weekly
  lock, the API gateway and "Prime ngay" still treat them as unknown, so nothing acts on old data.
- **Signed, notarized, and downloaded from the store.** The macOS build is now signed with a
  Developer ID and notarized by Apple, so the downloaded `.dmg` opens without a Gatekeeper warning
  — no more right-click → Open or `xattr -cr`. Downloads move from GitHub Releases to
  store.xbirds.org/ai-account-switcher.

## [0.12.0] - 2026-10-07

### Added

- **Machine load in the overlay.** A compact footer under the quota bars shows CPU and RAM as small
  bars that turn amber then red as the Mac gets close to its limit (CPU 70/90%, RAM 80/92%, swap
  2/6 GB). Once anything is amber or red, a second line names the app holding the most memory and
  the one burning the most CPU — helper processes are grouped under their app, so an Electron tool
  at 40 GB shows up as one name. When the machine is about to choke, the overlay lights up even
  while faded so you can close the culprit before everything freezes. Toggle it with "Hiện CPU /
  RAM máy" in the overlay's gear panel or in Settings.

## [0.11.2] - 2026-10-04

### Fixed

- **Claude quota no longer disappears when Anthropic rate-limits the usage read.** On an HTTP 429
  the app now waits out the `Retry-After` the server sends instead of asking again every refresh
  (which only kept the account blocked longer). The card says it is rate-limited and when it will
  try again, notes this usually comes from many `claude` sessions running on the same account, and
  keeps showing the last quota numbers, marked as stale, instead of blanking them. The overlay does
  the same.

## [0.11.0] - 2026-09-30

### Added

- **Claude usage by account.** The Usage tab has a new Accounts view that splits Claude token usage
  and cost by the subscription login that actually ran each session (read from the session logs),
  so shared history across accounts is no longer lumped together. Each account shows its tokens,
  cost, sessions, last activity, per-model and per-project breakdown; pick several to compare or
  add them up. Accounts removed from the app keep their name and are marked "Removed", and older
  sessions that cannot be attributed are grouped as "Unknown account" so totals still match the
  Overview.

## [0.10.0] - 2026-09-18

### Added

- **Weekly lock to save an account's quota.** Each Claude, Codex, and opencode account can lock
  itself once its weekly limit reaches a threshold you pick (e.g. 80%). A locked account stays on the
  list but gives up its launcher command, and switching, Prime, auto-switch, the tray menu, and the
  API gateway all skip it. If the plain command was on it, the command moves to the healthiest other
  account. It unlocks by itself when the weekly limit resets. Unlocking by hand lets you use up the
  rest of the quota and turns the lock off until you enable it again.

## [0.9.0] - 2026-09-18

### Added

- **Hide accounts you do not want used by mistake.** A hidden account leaves the list, gives up its
  launcher command, and is skipped by auto-switch, the overlay, the tray menu, and the API gateway
  until you unhide it.

### Fixed

- **Cursor accounts showing "Couldn't read quota" while the CLI kept working.** Cursor's usage
  endpoint used to ignore the account id in front of the session token, so the app sent a fixed
  placeholder. It now checks that id against the token and rejects anything else, which turned every
  Cursor card into a read failure even though the token was still valid and `cursor-agent` ran fine.
  The id is now read from the token itself.

## [0.8.0] - 2026-09-10

### Added

- **Floating quota overlay.** A frameless, always-on-top window that keeps the quota bars visible
  while you work in a terminal or editor. It can be dragged, resized from the bottom-right grip,
  and stays on screen across Spaces and full-screen apps. Toggle it from the menu bar or Settings;
  it reopens where you left it.
- **The overlay fades out of the way.** It sits faint over whatever is underneath and becomes solid
  while the pointer is over it, with both levels adjustable. In click-through mode — where clicks
  pass straight through to the app behind — the pointer is tracked by the app, so hover-to-reveal
  still works.
- **Pick what the overlay shows.** Any combination of accounts across tools; picking nothing shows
  the account each CLI is currently using.
- **Cursor CLI and opencode are now managed like Claude Code and Codex** — multiple accounts, a
  per-account command, switching the plain command, and per-account quota:
  - Cursor reports included / auto-model / named-model usage for the billing period, plus the plan.
  - opencode reports its rolling, weekly, and monthly Zen windows.
  - Each account signs in to its own profile, so tokens never mix: opencode via `XDG_DATA_HOME`,
    Cursor via an isolated credential file that its launcher passes in per invocation (the plain
    `HOME` is never moved, so the agent's own shell commands keep working).
- **Claude accounts show their plan** — Pro, Max 5x, Max 20x, or a team seat with the limits it
  actually gets (Team Max 5x), next to the quota bars, in the overlay and in the menu bar.
- **Unpriced models are called out in Usage.** When a model has no entry in the price data, the
  costs shown are marked as a lower bound instead of quietly omitting it.

### Fixed

- **The account in use is now read from the active-profile file, not from account state.** An
  account that hit 100% is marked exhausted, which previously made auto-switch skip the very case
  it exists for, and let a delete leave the plain command pointing at a removed profile.
- **Switching away from an API/proxy Codex account clears `OPENAI_API_KEY`.** An already-open
  terminal used to keep the previous account's key exported.
- **Streamed answers through the local API gateway are forwarded as they arrive.** Whole responses
  were buffered first, which delayed every token and let a long answer grow memory without a bound;
  non-streaming responses now have a size cap, and upstream connections have timeouts.
- **Token usage is no longer double-counted** when a Claude message is rewritten across two scans,
  and the gateway's usage file is written atomically under a lock.
- **Anthropic streaming usage keeps its input and cache counts** (they arrive in a different event
  than the output count).
- **OAuth tokens no longer appear in the process list** — quota requests pass their headers to curl
  over stdin instead of the command line.
- **Prime is no longer offered for a Claude window that is already active** but has not published
  its reset time yet.
- **Creating an account can't be double-submitted**, refresh failures surface instead of silently
  stopping the spinner, and a slow background refresh can no longer overwrite the result of a
  switch or delete.
- **The tool's own profile folder can't be chosen as its default config folder**, which used to
  break every other account's shared config when that account was deleted.
- **A Cursor account is no longer reported out of quota** when only its named-model API allowance is
  spent — Composer, Auto and Grok keep drawing from the rest of the plan, so that sub-limit is shown
  as a detail row instead of marking the account exhausted.

## [0.7.2] - 2026-07-12

### Added

- **Usage can now be explored by project folder.** The Projects view groups Claude Code and Codex
  token usage by the working directory recorded in each local session. It supports combined and
  per-tool views with token totals, estimated cost, session count, and last activity.
- **Each project has an expandable usage report.** Opening a project widens it across the panel and
  shows the same useful breakdowns as Overview: daily trend, model totals, and recent sessions.

### Changed

- **Large usage histories no longer freeze the app.** JSONL files are streamed instead of loaded
  whole, irrelevant Codex events are skipped before JSON parsing, and usage scans run away from the
  UI thread. The incremental cache keeps subsequent refreshes fast even on multi-gigabyte histories.

## [0.7.1] - 2026-07-11

### Changed

- **API/proxy model selection is now one clear flow.** Fetched gateway models and the `Custom…`
  choice live in the same dropdown; the manual model-id field only appears when `Custom…` is
  selected. Fetching models remains optional, and changing the gateway URL or API key safely moves
  the previous selection into the custom field instead of silently submitting a stale preset.

## [0.7.0] - 2026-07-10

### Removed

- **Scheduled auto session prime is gone.** The daily prime scheduler, the "extend the session"
  reminders/auto-extend, the "Auto Session" tab, and the macOS wake daemons (pmset wake helper +
  headless prime daemon) have all been removed. Every incident this app spent months chasing —
  folder-permission popups, DarkWake keychain failures, and worst of all a background token refresh
  that logged a live `claude` terminal session out and forced a manual `/login` — came from those
  unattended background paths. Verified live 2026-07-08/09 that even letting the `claude` CLI refresh
  its own token in the background is not multi-session-safe: it can still evict an interactive session
  on the same account. So the app no longer runs any scheduled or background prime, and never spawns
  a CLI or rotates a token on its own.

### Changed

- **"Prime ngay" is now the only priming path, and it is deliberately minimal.** Pressing it opens a
  fresh 5-hour window on demand with a single plain HTTP request using the account's existing token:
  it can never rotate a token or disturb a running CLI session. It runs one attempt (send once,
  confirm briefly) with no background retries — if it doesn't confirm, press it again. An expired
  token is reported as "open `claude` and log in yourself," never auto-refreshed.
- **"Làm mới token" only re-checks the token now.** It clears a transient 401 if the token is still
  valid, and otherwise tells you to log in manually — it never spawns the CLI to refresh.

### Migration

- If you had the auto-prime wake daemons installed, open the app → **Settings**: when leftover
  daemons are detected you'll see a one-tap **"Gỡ daemon cũ"** button that removes them (one admin
  prompt). The app also clears any stale pmset wake and prime bookkeeping on first launch.

## [0.6.3] - 2026-07-07

### Fixed

- **Claude scheduled auto-prime no longer triggers macOS folder-permission prompts.** v0.6.2 excluded
  dynamic prompt sections from Claude's background invocation, but that flag only moves cwd/git-status
  context out of the system prompt — it does not skip collecting it. Claude Code still ran `git
  remote`/`git ls-files` against the current directory on every invocation, including a plain `-p hi`
  background prime. Live TCC logs confirmed macOS attributes that `git` child process's
  `SystemPolicyAllFiles` preflight to the spawning app, producing the folder-permission popup and
  stalling the CLI until the scheduler's timeout killed it. Background Claude primes now shadow `git`
  on the child's `PATH` with a no-op stand-in, so the real `git` binary never runs and there is nothing
  for macOS to prompt for. Verified live: the CLI still authenticates and completes normally, in
  seconds instead of stalling for the full timeout.

## [0.6.2] - 2026-07-06

### Fixed

- **Claude scheduled auto-prime no longer stalls behind macOS folder-permission prompts.** Claude
  Code 2.1.201 can spawn `git` during startup to build dynamic cwd/git-status prompt context even
  for a one-message background prime. When the GUI app is responsible for that child process, macOS
  may show a `SystemPolicyAllFiles` permission prompt and leave the CLI hanging until the scheduler's
  timeout. Background Claude primes now exclude dynamic prompt sections and run from the app-owned
  `.prime-home` directory while keeping `CLAUDE_CONFIG_DIR` pointed at the selected account, so the
  token refresh/prime request can complete without touching protected user folders.

## [0.6.1] - 2026-07-05

### Added

- **Codex usage-limit reset credits are now visible per account.** The app reads Codex's live reset
  credit summary and, when available, the detailed reset-credit list with expiry timestamps. Each
  Codex subscription account card shows a compact reset-credit action in the bottom icon row; click
  it to open a modal with the number of available resets and each credit's expiry. Accounts with no
  reset credits show `0 available` instead of silently hiding the state. API/proxy accounts still
  omit this because they do not expose provider quota/reset-credit data.

### Changed

- **Codex quota refresh now preserves existing quota behavior while enriching the snapshot.** The
  reset-credit detail request is best-effort: if Codex returns only the summary count, or the detail
  endpoint is temporarily unavailable, the normal 5-hour/weekly quota read still succeeds and the UI
  falls back to the data it has.

## [0.6.0] - 2026-07-03

### Fixed

- **Codex auto-prime now waits for the priming response stream to finish before claiming the send
  succeeded.** The Codex responses endpoint opens an SSE stream; treating the initial HTTP 2xx as
  success and immediately dropping the stream could cancel the tiny turn before provider accounting
  anchored the 5-hour window. The app now drains the stream, keeps the prompt lightweight (`OK`
  only), and only then starts confirmation, so "sent OK" means the provider saw a completed request.

## [0.5.22] - 2026-07-03

### Changed

- **Auto-prime log now reads newest-first (latest entry at the TOP).** No more scrolling to the
  bottom to see what just happened — the most recent line, including each attempt's final
  SUCCESS/FAIL, is at the top of the file.
- **Far less log noise from Codex confirmation.** A Codex window that stays "rolling" used to log two
  lines for every one of up to 12 polls per round (hundreds of lines across a 45-minute retry), which
  buried every other account's result. Each confirm burst now writes a single summary line ("vẫn
  rolling sau N poll / Ns → chưa neo"), so a failing Codex account no longer drowns out the log.

## [0.5.21] - 2026-07-02

### Changed

- **Auto-prime log now spells out the token situation and the next step.** Each Claude attempt logs
  when the token expires (e.g. "token còn hạn tới 11:40"), and when a prime is deferred because the
  token expired while the Mac was asleep it says so plainly ("keychain đang khóa (máy ngủ) → HOÃN,
  prime lại khi máy thức") instead of a vague failure. Errors that need you (a login prompt, or an
  org that disabled OAuth) now carry a one-line hint pointing at the real fix, rather than implying a
  retry will resolve it.

## [0.5.20] - 2026-06-30

### Changed

- **The app no longer refreshes Claude tokens itself — switching/priming can never log a CLI session
  out.** Anthropic's OAuth refresh token is single-use, so when the app rotated it, any live or
  overnight `claude` session on that account lost its token chain and was forced to `/login` — the
  opposite of what an account switcher should do. The app now never runs the refresh grant and never
  writes the keychain. When a scheduled prime finds an expired token it hands the whole job to the
  account's own `claude` CLI (one background run that refreshes the CLI's own token — the mechanism
  concurrent CLI sessions already share safely — and sends the priming request). A still-valid token
  primes directly over HTTP as before. The "Làm mới token" button likewise renews through the CLI.
- **No more macOS folder-permission popups from background priming.** The `claude` CLI is launched
  with an app-owned empty HOME directory, so its startup checks for Desktop/Documents/Downloads land
  outside the protected folders macOS guards — nothing to prompt for — while credentials still load
  from the account's own config dir. And because the app no longer writes the keychain, it no longer
  triggers the keychain password prompt either.

## [0.5.19] - 2026-06-29

### Fixed

- **Scheduled morning primes now work while the Mac is asleep, not only after you open it.** A prime
  that ran during a background (DarkWake) wake couldn't read the Claude token: it lives in the login
  keychain, which stays locked until you log in, so the prime saw "no token" and failed until you
  opened the Mac and unlocked it (the token was only read once you arrived, hours late). For
  app-managed accounts (those the app created with their own profile folder — not the machine's
  default `~/.claude`), the app now also keeps the credential in the profile's `.credentials.json`
  file, which a background prime can read with the keychain still locked. The file is written
  owner-only and is kept in sync with the keychain: a refresh updates both, and whichever holds the
  newer token wins, so the two never diverge and a stale copy can't be used. The machine's default
  account is unchanged — it keeps using the keychain exactly as before.

## [0.5.18] - 2026-06-27

### Changed

- **Auto-prime now logs every step of each attempt, so a failure shows exactly where it stopped.**
  The activity log previously recorded only START and the final outcome — a failed prime read
  START → (silence) → FAIL, with no way to tell whether the token refresh was rate-limited, the send
  failed, or confirmation was still waiting for the window to anchor. Each attempt now appends a line
  per action (token check/refresh, window classification, each send try, each confirm poll), and a
  PENDING line is written for every retry round instead of only the first. Idle/held accounts that
  have nothing to do still log nothing, so the extra detail only appears for attempts actually doing
  work.

## [0.5.17] - 2026-06-27

### Fixed

- **Unattended priming now survives the Mac sleeping between primes.** The pmset wake for the *next*
  prime was only re-armed on a settings change or an in-flight retry — never after a normal prime
  batch finished. With the app closed, the wake request stayed frozen at a past time, so pmset held
  no future wake and the Mac never rose for the next day's prime (the observed failure: a 06:00
  start, then silence until the app was reopened at night). The scheduler now re-arms the next wake
  at the end of every prime tick, and since the headless prime daemon runs that tick each minute
  while awake, the wake for the next prime/defer/retry is always kept current — derived from saved
  state, so it works with the GUI closed. The wake request is only rewritten when the target time
  actually changes, so a steady schedule no longer re-runs `pmset` every minute.

- **Codex "Prime now" no longer reports a false failure when the window anchors slowly.** Sending a
  minimal request opens a fresh Codex 5-hour window, but the reset time settles from "rolling" to a
  fixed value after a variable delay. Confirmation now polls more densely (every 10s, up to ~125s
  per tick) and the manual deadline was extended to 12 minutes (≈6 retry rounds), so a slow anchor
  is recognised instead of timing out — without sending anything heavier (no extra quota).

- **Fewer keychain prompts when renewing a Claude token.** The token refresh now reads and writes the
  credential through a single `security` path and registers the item for prompt-free access, so a
  renewal no longer triggers several macOS keychain dialogs in a row.

## [0.5.16] - 2026-06-25

### Added

- **"Làm mới token" button on an account whose quota read failed with a 401/403.** When a Claude
  subscription account's stored OAuth token has expired, its card shows a quota error; you can now
  renew the token in one tap instead of opening Claude Code. It uses the same safe refresh as the
  scheduled prime and re-reads the quota immediately afterward. The button appears only on Claude
  subscription accounts and only on an auth error, and the daytime quota read stays read-only — the
  refresh runs only when *you* click, since you know no `claude` CLI session is using the account at
  that moment (rotating the single-use refresh token while a session held it would log it out). If
  the refresh endpoint rate-limits the request, the toast says to try again shortly.

## [0.5.15] - 2026-06-25

### Fixed

- **Scheduled morning primes no longer fail when a Claude token has expired.** A prime sends a
  minimal request to open a fresh 5-hour window, but it ran with whatever access token was stored —
  and a token that had expired overnight made the prime fail at its deadline with a confusing
  "couldn't confirm session". The prime now checks the token's expiry **offline** (from the stored
  `expiresAt`, no network call) and, only when it has expired or is within 10 minutes of expiring,
  renews it via the OAuth refresh-token grant before sending. A still-valid token is used as-is and
  never touches the (rate-limit-sensitive) token endpoint.

  This refresh is **scoped to the prime path only**, which runs at a scheduled early-morning hour
  when no `claude` CLI session is using the account — so rotating the single-use refresh token is
  safe there. The daytime quota read stays strictly read-only (the v0.5.13 behaviour), so switching
  accounts still never logs a live session out. If the refresh endpoint rate-limits the request
  (HTTP 429), the prime backs off and the scheduler retries on its next 5-minute tick rather than
  hammering the endpoint. The rotated credential is written back to the keychain and read back to
  confirm it landed before the prime proceeds, so a write that misses can't strand the account.

## [0.5.14] - 2026-06-24

### Added

- **"Clean up old account data" in the Auto Session tab.** Lists leftover profile folders from
  accounts you've removed, with each folder's size and an "in use" warning when it was modified
  recently (likely a running CLI session). You delete each one explicitly — nothing is removed
  automatically.

### Fixed

- **Stopped automatically deleting leftover account folders on startup.** A folder that isn't in the
  app's account list can still be a live profile another CLI session uses directly, so silently
  removing it could destroy that session's data. Cleanup is now opt-in via the action above.
- **Preserve data when linking an account into the shared store.** Turning an account's real
  transcript/memory folder into a shared link now moves it aside first and only discards it once
  every file is confirmed present in the shared store — closing a window where a file could be lost
  to a concurrent write or a name collision.

## [0.5.13] - 2026-06-24

### Fixed

- **No more "Please run /login" (401) when switching Claude accounts.** Reading an account's quota
  no longer refreshes its OAuth token. Since v0.5.12 the app refreshed near-expiry tokens itself and
  wrote the rotated credential back to the keychain — but OAuth refresh tokens are single-use, so
  rotating one invalidated the token a live Claude Code session on that account still held, forcing a
  re-login (the account's stored credential could even be left with an empty refresh token). The app
  is now strictly read-only for tokens: it reads the current access token and never refreshes,
  rotates, or writes credentials. Claude Code owns the token lifecycle, so switching accounts can no
  longer log a session out. The same read-only change applies to Codex (whose ~8-day tokens made the
  bug rare but possible). Trade-off: an account left unused past its access-token lifetime shows its
  quota as unavailable until you next open its CLI, which renews the token conflict-free.
- **"Prime now" returns instantly instead of spinning for up to ~2.5 minutes.** The button used to
  block while the whole send-and-confirm ran (the confirmation polling alone could sleep that long).
  It now starts the prime in the background, returns immediately, and reports the final result via a
  notification when it completes.
- **Claude prime confirmation is faster and more reliable.** Confirmation now treats the usage
  endpoint's active-session signal (a window that just transitioned to active) as proof the window
  opened, instead of waiting for the reset timestamp to change — which the provider can take many
  minutes to report, occasionally causing a scheduled prime to miss its deadline. It reads first and
  only sleeps if not yet confirmed, so the common "opened instantly" case returns in about a second.
  Priming an account whose window is still running correctly reports the existing window rather than a
  false new one.

### Changed

- **Newly added accounts share memory and chat history immediately.** The shared-store link for an
  account's transcripts/memory is now ensured on every refresh, so an account that was created but
  never switched into no longer keeps its memory to itself until the next switch, login, or restart.

## [0.5.12] - 2026-06-23

### Fixed

- **Scheduled and manual Codex primes now confirm reliably.** A bare "hi" anchors the Codex 5-hour
  window, but the freshly anchored reset sits at roughly "now + 5h" for the first ~90 seconds, so the
  previous two-reads-75s-apart drift check (and the later "reset clearly inside the window" check)
  often reported failure even though the session had opened. Confirmation now polls the live window
  and succeeds as soon as the reset epoch is observed **unchanged across two reads** (a fixed,
  anchored reset stays put, while a rolling placeholder advances with the clock) — typically within
  15–30 seconds — tolerating a slow anchor or a transient read error. The poll is bounded by both a
  poll count and a hard wall-clock budget so a scheduler tick is never cut off mid-confirmation.
- **Claude OAuth token refresh now happens over HTTP instead of launching the Claude CLI.** Reading a
  Claude account's quota when its token was near expiry previously spawned `claude` to refresh,
  which made macOS attribute the CLI's protected-folder preflight (Desktop/Documents/Downloads) to
  AI Account Switcher and pop a permission prompt. The refresh now uses the stored refresh token
  directly and writes the rotated credential back through the native keychain API — no subprocess,
  no folder prompt. Concurrent refreshes for the same account are serialized, and the credential
  write is retried to avoid stranding an account on a transient keychain error.

## [0.5.11] - 2026-06-23

### Fixed

- **Claude manual and scheduled primes now send directly over HTTP.** Prime no longer starts the
  Claude Code CLI just to send the minimal background request, avoiding macOS Apple Music/Media
  Library permission prompts caused by Claude's sandbox/tool preflights. The existing scheduler,
  pmset wake helper, retry, hold/defer, and reset-confirmation flow are unchanged.

## [0.5.10] - 2026-06-22

### Fixed

- **Codex “Prime ngay” now runs successfully outside a Git repository.** The app previously
  launched `codex exec hi` from `/`, so Codex rejected the request with exit 1 after the v0.5.9 PATH
  fix. Background Codex primes now use an ephemeral, read-only automation invocation with the
  account profile as the working directory and `--skip-git-repo-check`.
- **Background Claude prime/token refresh no longer scans user projects or triggers protected-folder
  permission prompts.** The isolated invocation disables project, plugin, hook, and MCP
  customizations, avoids session persistence, and runs inside the account profile instead of
  loading shared paths that may point at Desktop, Documents, Downloads, mounted volumes, or other
  macOS-protected locations.
- **CLI prime failures now include a concise stderr reason.** Future failures report the actual
  Codex/Claude error instead of only an opaque numeric exit code.
- **Claude quota now self-recovers from stale OAuth/Keychain state reported as HTTP 401 or 429.**
  The app runs one isolated Claude CLI refresh, reloads the persisted token, and retries the usage
  endpoint once—the same recovery users observed after opening `claude` manually.
- **Recovery is bounded per account.** Each Claude profile can trigger at most one recovery within
  five minutes; network errors and server 5xx responses do not invoke the CLI, preventing retry
  loops and excess requests.
- **Auto Session documentation now matches confirmation semantics.** A successful CLI/HTTP send is
  only a pending request; the app reports an opened session only after the provider reset state is
  verified. Locked login Keychains and unknown quota states remain retryable/fail-closed rather
  than being presented as successful primes.
- **Claude background requests no longer trigger macOS protected-folder prompts.** Safe mode alone
  still initialized Claude's built-in tool/sandbox layer. Prime and OAuth recovery now explicitly
  disable tools, settings sources, MCP, Chrome integration, slash commands, and prompt suggestions,
  keeping the invocation API-only while preserving OAuth refresh.
- **Codex prime no longer starts the Codex agent runtime or Git discovery.** Manual and scheduled
  primes now call Codex's response endpoint directly with the selected profile's OAuth token, then
  verify the live quota reset. This avoids Git/sandbox preflights for Desktop, Documents, Downloads,
  Media Library, and other protected locations.

## [0.5.9] - 2026-06-22

### Fixed

- **Codex manual and scheduled primes no longer fail with `CLI exit 127`.** GUI apps and the
  user-scoped LaunchDaemon now give CLI subprocesses a deterministic PATH containing common Node,
  Homebrew, npm, pnpm, Bun, Cargo, and system binary locations. This allows npm-installed Codex
  scripts using `#!/usr/bin/env node` to run while preserving each account's isolated `CODEX_HOME`.
- **Claude now shows “Prime ngay” when no five-hour session is active.** A successful Claude usage
  response with `resets_at: null` is treated as no anchored session even when utilization is
  non-zero or omitted; read/authentication errors remain unknown and fail closed.
- **Pending prime copy no longer claims a session is already opening.** The UI says the prime
  request was sent and is awaiting confirmation, and only reports an opened session after a new
  reset has been verified.

## [0.5.8] - 2026-06-21

### Fixed

- **Auto Session now verifies and retries scheduled primes before declaring success.** Codex primes
  require a stable fixed-reset proof, Claude primes require the reset window to move from the
  baseline, and both keep retrying within the bounded catch-up/deadline window instead of marking a
  send-only attempt as successful.
- **Prime attempts now finish crash-safely and log their source clearly.** Terminal state is
  finalized atomically across `prime-runtime.json`, `state.json`, and the activity log, so a crash
  cannot silently lose or duplicate a result. Activity log lines now include the trigger source
  (`SCHEDULE`, `AUTO-EXTEND`, `EXTEND`, or `MANUAL`) plus an attempt id, while terminal result
  lines use a separate marker so they are not hidden by earlier START/PENDING entries.

## [0.5.7] - 2026-06-20

### Added

- **Auto Session can now send due prime requests after a sleeping Mac wakes.** The pmset helper still
  schedules the wake, and a separate user-scoped LaunchDaemon runs the app in `--prime-headless`
  mode once per minute while awake. It runs under the current macOS user/profile, sets `HOME`/`USER`
  explicitly, and uses the app's own per-account config instead of root's `/var/root` state.

### Fixed

- **Headless and GUI priming are serialized across processes.** A file lock plus per-slot claim
  markers prevent the GUI scheduler and the headless daemon from sending the same scheduled/extend
  prime twice, even if one process still has stale in-memory state.
- **Locked Keychain is treated as retryable.** If Claude/Codex tokens cannot be read while the Mac
  is locked, the prime claim is released so later ticks can try again after the user unlocks. The UI
  now says it sends a prime request instead of guaranteeing a new session opened.

## [0.5.6] - 2026-06-20

### Fixed

- **Auto Session no longer logs "HOÃN" through the night or misses the morning anchor.** A held
  scheduled prime (the old 5h window was still live) used to re-attempt on every wake, re-logging
  "HOÃN", and planted a defer at the old window's end (~midnight) that stole the next morning's
  wake — so the 06:30 anchor never fired. A scheduled Hold now consumes the day's slot (one-shot,
  like a success) and does NOT arm a defer; only an armed extend defers-and-retries.
- **A daily anchor is only "due" within a bounded catch-up window.** The due test was a string
  compare (`now >= time`) that treated every minute after the anchor until midnight as due, so a
  06:30 anchor stayed due all evening and a late-waking machine fired a pointless prime into the
  live window. It now primes only within 60 minutes past the anchor, otherwise waits for tomorrow.
- **Setting a time in the evening schedules the next morning, not an immediate catch-up.** A new
  `activeFrom` date defers a freshly created/edited (or just-enabled) schedule to its next
  occurrence when today's anchor already passed beyond the catch-up window.
- **"Prime ngay" now shows correctly for Codex and ended Claude windows.** The button never
  appeared for Codex (its `/wham/usage` reset_at rolls forward until a request anchors the window)
  and stayed hidden for ended Claude windows (a null reset_at was read as "unknown → hide"). The
  backend now classifies the window and emits a provider-aware `primeAvailable` flag the UI reads,
  failing closed on a genuinely unknown state.

## [0.5.5] - 2026-06-18

### Fixed

- **Activity log no longer spams on an unrefreshable token.** A repeating skip/hold with an
  unchanged result (e.g. an expired token that can't refresh while offline) was appended to
  the log every minute. It now logs only on a change, a manual attempt, or a terminal outcome.
- **A manual "Prime ngay" (or a one-time extend) no longer cancels the daily scheduled prime.**
  Only a genuinely scheduled run now marks the day's slot consumed, so a manual prime at 06:00
  doesn't suppress the 11:00 daily anchor.
- **Changing an account's daily time no longer disarms an active auto-extend.** The pending
  defer that belongs to an armed extend is preserved across a schedule-time change.
- **The Mac wake is no longer dropped near a prime time.** A wake instant already in the past
  (e.g. computed at 10:55 for an 11:00 prime with a 10-minute lead) is rolled to the next day
  instead of erasing every account's wake for that recompute.
- **"Prime ngay" shows a neutral (blue) info toast when the window is still running** — not a
  green success toast — so a hold no longer looks like something was opened.

## [0.5.4] - 2026-06-18

### Fixed

- **"Out of quota" notification no longer repeats every few minutes.** It fired on every
  quota refresh while an account stayed exhausted, so the 5-minute poller re-notified for
  the same window over and over. It now fires only once — on the transition into exhausted —
  and again only if the account recovers and is exhausted anew.

## [0.5.3] - 2026-06-18

### Fixed

- **Expired Claude tokens now actually refresh — fixes recurring HTTP 401 on quota reads.**
  When a Claude OAuth token was within 5 minutes of expiry, the app ran `claude auth status`
  to refresh it — but that command only *reports* the login (it returns `loggedIn: true`
  without touching the token), so the expired token stayed in place and the next usage call
  returned 401. The app now runs a minimal `claude -p hi --max-turns 1`, which hits the API
  and makes the CLI refresh its OAuth token and write the new one back to the keychain.

## [0.5.2] - 2026-06-18

### Fixed

- **Notifications show a readable local time, not a raw UTC string.** The "Out of quota"
  notification printed the reset as `…T11:20:00+00:00`, which reads as 11:20 and gets
  mistaken for a morning time when it is actually 18:20 in a +7 zone. It now shows the
  local time with an explicit offset label, e.g. `resets at 18:20 (UTC+7)`. (This was not
  a wrong-timestamp bug — the instant was always correct, just displayed in UTC.)

## [0.5.1] - 2026-06-18

### Fixed

- **Codex quota now reads the live number for every account, including "Default (máy)".**
  The default account read its 5-hour usage from the local Codex rollout file, which only
  updates when the CLI runs — so it could show a months-old percentage that Refresh never
  changed, while a profile account on the same login showed the live number. All accounts
  now read the per-account usage endpoint first (live, correct per token); the rollout file
  is only a fallback if the endpoint is unreachable.
- **"Prime ngay" no longer shows a red error when the window is simply still running.**
  A hold (the current window hasn't ended yet, e.g. because another account on the same
  login just refreshed it) is reported as a neutral info toast, not a failure.

## [0.5.0] - 2026-06-18

### Added

- **"Prime ngay" — open a new 5-hour window on demand.** When an account's window has
  ended, a button on the Claude/Codex card opens the next window right away, so you
  don't have to drop to a terminal and send a message by hand. A toast reports the
  result (opened / old window still running / token expired / send failed). A manual
  attempt is a single fast send (no long retry), and a manual failure never consumes
  that day's scheduled prime.

### Fixed

- **Auto-extend no longer fires too early.** Previously, when a window had ≤30 minutes
  left, auto-extend armed immediately and the scheduler retried every minute — the old
  window was still running, so each attempt only logged "HOÃN", filling the log and
  often failing right at the boundary. Auto-extend now defers to just after the window
  actually ends (a small grace absorbs provider clock skew), priming once, cleanly.
- **Mac self-wake survives the gap before a prime.** The wake lead grew from 5 to 10
  minutes, and the app now holds the Mac awake (`caffeinate`) both while a prime runs
  and across the wait between the pmset wake and a deferred prime — so the machine no
  longer idle-sleeps before the window-ending it woke up for.
- **Disabling / toggling off auto-extend cancels any already-armed extend**, and the
  next wake is recomputed, so the Mac doesn't wake for a prime that's no longer going
  to happen. A scheduled defer left on a disabled account is also cleared.
- **Token refresh before quota reads now resolves the CLI's full path**, so a GUI launch
  with a minimal PATH can still refresh an expired Claude token instead of silently
  skipping it and 401-ing.

### Changed

- **Calmer extend UI.** The window-ending prompt is now one quiet inline line
  ("Phiên còn 20′ · Gia hạn") instead of an orange two-button banner on every card,
  and several accounts ending at once collapse into a single notification.

## [0.4.0] - 2026-06-16

### Added

- **Auto Session — anchor your 5-hour reset to your work rhythm.** A new tab that
  sends a minimal "hi" to a Claude/Codex subscription account at a time you choose,
  so a fresh 5-hour window opens before you start coding instead of mid-session.
  Each account has one daily prime time and primes at most once per day.
- **Mac self-wake (pmset).** Optionally install a one-time privileged helper so the
  Mac wakes itself ~5 minutes before a prime, runs it, and goes back to sleep — no
  need to keep the machine on. Asks for admin once at install; falls back to
  "prime when the machine is awake / app is open" when not installed.
- **On-demand extend.** When a 5-hour window is about to end (≤30 minutes), the app
  notifies and shows an "extend?" button on the account so you can open the next
  window the moment the current one ends and keep coding without waiting. It asks
  first by default; an optional per-account "auto-extend" toggle does it silently.
- **Prime priming via the account's own CLI.** Priming runs `claude -p` / `codex exec`
  with the account's config dir so the CLI refreshes its own token and uses the
  provider's exact endpoint — robust against token expiry (the 401 that bare token
  calls hit). A direct HTTP call remains a fallback.
- **Activity log + stats.** Every prime (success, hold, skip, fail, late) is logged
  with the exact reason; a per-day stats table summarizes outcomes, and the log file
  can be opened or revealed from the tab.
- **Live status on the account.** Subscription Claude/Codex accounts show their
  auto-prime state, anchor time, and an estimated next reset; the displayed quota
  refreshes immediately after a successful prime.

### Fixed

- Quota reads now refresh an expired access token before calling the usage endpoint
  for both Claude and Codex, fixing intermittent 401s.

## [0.3.0] - 2026-06-15

### Added

- **Local API gateway.** Run a local OpenAI/Anthropic-compatible server for Claude
  Code and Codex subscription accounts, with `/v1/models`, `/v1/messages`,
  `/v1/chat/completions`, `/v1/responses`, and Codex direct proxy endpoints.
- **9router-style combos.** Define named model combos with ordered fallback members
  and per-combo rotation strategy, then expose each combo as a gateway model.
- **Gateway API keys.** Create, reveal, copy, enable/disable, and delete local
  gateway keys from the app. Keys are masked in snapshots and persisted locally.
- **Subscription account rotation.** Toggle which Claude/Codex subscription
  accounts may serve gateway traffic, rotate with round-robin or fill-first, honor
  quota thresholds, and cool accounts down when upstreams ask clients to retry
  later.
- **Virtual CLI accounts.** Create local Claude/Codex launcher accounts that point
  at the local gateway and pin either a combo or a single discovered model.
- **Gateway usage report.** Track real token usage for streaming gateway requests
  by combo, key, account, and tool.

### Changed

- API/proxy account creation now uses a modal, fetches gateway models before
  choosing a model, supports Claude Code as well as Codex, and can optionally add
  Codex bypass flags to generated launchers.
- Notifications now use a unified top-right toast, and API tab controls use the
  app's current toggle/status/button styling.
- The release workflow now publishes GitHub Releases immediately when a version
  tag is pushed, instead of leaving them as drafts.

### Fixed

- Gateway forwarding now passes through upstream errors, retry headers, and retry
  cooldowns instead of hiding them behind fallback responses.
- Anthropic-to-Codex and OpenAI Responses translations now strip incompatible
  client-only fields, set required Codex `/responses` fields, preserve usable SSE
  envelopes, flatten chat tools, and drop nameless tools rejected by Anthropic.
- Gateway startup is non-blocking and no longer hangs on model discovery.
- Clipboard copy actions use the real Tauri clipboard plugin when running in the
  desktop app.

## [0.2.0] - 2026-06-14

### Added

- **Menu-bar tray.** A macOS menu-bar icon with a native menu to quick-switch
  Claude Code / Codex accounts without opening the window. The active account is
  marked with a checkmark and each row shows its quota % and plan. Includes a
  custom monochrome (template) tray icon that adapts to light/dark menu bars.
- **Close to tray.** Closing the main window hides it to the tray instead of
  quitting; the background quota poller keeps running. Reopen from the tray or by
  clicking the Dock icon. Quit from the tray menu.
- **Subscription plan badges.** Reads the plan (Plus / Pro / Max) from each tool's
  usage API and shows it next to the account name (and in the tray menu).
- **Per-tool auto-switch.** Claude and Codex now have independent auto-switch
  settings (enable + threshold) instead of one global toggle. Existing settings
  are migrated automatically.
- **Usage "All" tab.** An aggregated view that merges token usage and estimated
  cost across all tools, alongside the per-tool tabs.

### Changed

- **Tidier account cards.** Compact single-line quota rows with an inline reset
  time, the launcher command shown as a small inline chip next to the name, and a
  hidden profile fingerprint. Reduced padding and spacing.
- **Modernised borders.** Hairline borders with a subtle top edge-highlight and
  consistent design tokens (replacing ad-hoc border colours) across cards, panels,
  inputs, buttons and the auto-switch controls.

### Fixed

- The window could not be moved because the drag region had no permission. Granted
  `core:window:allow-start-dragging` so the title-bar area drags the window again.

## [0.1.0] - 2026-06-02

### Added

- Initial release. Manage and switch between multiple accounts for **Claude Code**,
  **Codex** and **Antigravity IDE** from one macOS app.
- Per-account isolated config dirs and dedicated `claude-<name>` / `codex-<name>`
  commands to run accounts in parallel; the bare `claude` / `codex` command follows
  the selected account (with an `aisw` sync helper).
- Antigravity login-token switching (quit/reopen the IDE around each swap), accounts
  identified by Google avatar with duplicate detection.
- Quota reading (5-hour / weekly for Claude & Codex, per-model for Antigravity) and a
  token usage + cost tab.
- API / proxy gateway accounts for Claude Code and Codex.
- Universal macOS `.dmg` release via GitHub Actions.

[0.5.11]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.11
[0.5.10]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.10
[0.5.9]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.9
[0.5.8]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.8
[0.5.7]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.7
[0.5.6]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.6
[0.5.5]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.5
[0.5.4]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.4
[0.5.3]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.3
[0.5.2]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.2
[0.5.1]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.1
[0.5.0]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.5.0
[0.4.0]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.4.0
[0.3.0]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.3.0
[0.2.0]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.2.0
[0.1.0]: https://github.com/hoangpm96/ai-switcher/releases/tag/v0.1.0
