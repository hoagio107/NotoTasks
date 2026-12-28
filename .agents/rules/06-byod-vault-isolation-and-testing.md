# BYOD Multi-Account Vault Isolation & Anti-Vibe Testing Standards

All storage, auth, sync, Desktop, Widget, Daemon, Smooth-interop, and Android code in `E:\NotoTasks` MUST preserve these Bring-Your-Own-Data (BYOD) isolation invariants and verification gates.

## 1. Per-Account Vault & Credential Isolation

1. **Deterministic Account Vault Paths**:
   - Every identity maps to an isolated vault via `vault_dir_for_profile(data_dir, &key)`:
     - Offline local profile: `<data_dir>/vaults/local`
     - Google account (by immutable OIDC `sub`): `<data_dir>/vaults/google_<sha256_16>`
     - pCloud account (by immutable numeric `uid`, rejecting `uid == 0`): `<data_dir>/vaults/pcloud_<uid>`
2. **One-Time Atomic Legacy Vault Claim**:
   - Legacy single-vault folders (`<data_dir>/vault`) are migrated AT MOST ONCE using OS-atomic `OpenOptions::create_new(true)` on `.localnote/vault_migrated_owner.txt` BEFORE copying files (rolling back the marker on copy error).
   - Once claimed, neither Desktop, Widget, Daemon, nor legacy GPUI may fall back to `<data_dir>/vault` (always resolve through `resolve_nototasks_fallback_vault_dir`).
3. **UID-Isolated Credential Slots & Atomic Sign-Out**:
   - pCloud bearer tokens MUST live in UID-scoped keyring slots (`uid:<uid>`) loaded strictly via `load_active_pcloud_bearer` (never legacy global `load_pcloud_bearer` outside `crates/notoplus-auth/`, mechanically enforced by `source_checks.rs`).
   - On sign-out (`disconnect_pcloud`), delete keyring secrets BEFORE deleting `pcloud_account.json` so transient keyring errors never orphan live tokens.
   - On account removal (`AuthSessionManager::remove_account`), delete cached avatar files alongside keyring secrets.
4. **Crash-Safe Local -> Cloud Onboarding (`PendingOnboardingMarker`)**:
   - Upgrading a non-empty `Local` vault into a fresh Cloud vault MUST pause, persist `pending_cloud_onboarding.json` (`save_pending_onboarding_marker`), and wait for explicit user choice (**Merge Local** vs **Keep Separate**).
   - Closing the app or suffering Android process death MUST restore the prompt on next startup while keeping the active vault bound to `Local`.
   - Clearing the pending marker/modal MUST happen ONLY AFTER merge and target vault activation succeed.
   - Cloud sync MUST fail closed whenever onboarding is pending OR `active_profile_key == Local` OR `active_profile_key != desired_profile_key`.
5. **Generation Fencing, Single-Flight & Shared-Device Wipe**:
   - Tag every asynchronous reload, cloud sync completion, and provider list refresh with a monotonic `vault_generation` counter and drop stale results from previous accounts.
   - Serialize shared-device cache wipes (`wipe_cloud_profile_vault_cache`) against active syncs (`SyncSingleFlight` / `state.syncing`) and pending disk writers (`SerializedTasksWriter::invalidate_pending()`), and NEVER wipe `VaultProfileKey::Local`.
   - Switching accounts or signing out MUST clear all per-account UI caches (selected project/tag/filters, open editors, notifications, due-key dedup sets, Pomodoro attached task, and per-account focus sessions).

## 2. Two-Phase Cloud Sync & Cross-Process Prefs Integrity

1. **Mandatory Pre-Sync Rotating Backup**:
   - Both Google Drive (`manual_sync.rs`) and pCloud (`pcloud_tasks_sync.rs`) sync engines MUST call `create_rotating_tasks_backup` before overwriting local `tasks.json` (mechanically enforced by `source_checks.rs`), using unique monotonic filenames so rapid bursts never prune the newest backup.
2. **Two-Phase Sync Separation (CAS Safety)**:
   - **Phase 1**: Pull remote `nototasks_data.json` (handling duplicate Drive files cleanly), LWW-merge with tombstones, and push with CAS revision retry (`MAX_REVISION_RETRIES = 2`) with ZERO external Google Tasks mutations inside the retry loop.
   - **Phase 2**: Run the optional independent Google Tasks 2-way bridge ONCE after Phase 1 settles, preserve user mapping/toggle preferences when committing `google_tasks_sync.json`, and push resulting updates back to Cloud.
3. **Cross-Process Prefs Safety**:
   - Multi-process writers (`tasks-desktop-d2d`, `reminder-daemon`, companion shell) MUST persist `tasks_desktop_prefs.json` strictly via `save_desktop_prefs_three_way_locked_hlc` (mechanically enforced by `source_checks.rs`), NEVER unlocked `save_desktop_prefs`.
   - Per-account `focus_sessions` belong exclusively in each account's isolated `tasks.json` — never merge global `tasks_desktop_prefs.json` focus history across signed-in accounts.

## 3. Anti-Vibe Testing & Verification Discipline

1. **Behavior & Negative Contracts Over Theater Tests**:
   - Assert observable files, uploaded JSON payloads, tombstones, revision CAS retries, error retention, and cross-account denial (IDOR / isolation). Never write tests that discard return values or only assert mocks were called.
2. **Mutation & Boundary Testing on Core Isolation/Sync Modules**:
   - Periodically verify core storage/auth/sync modules with `cargo mutants` (e.g., `cargo mutants -p notoplus-storage --file crates/notoplus-storage/src/vault_isolation.rs --timeout 30`) and eliminate meaningful surviving mutants.
   - Test boundary inputs: corrupt JSON, `uid == 0`, same-millisecond backup bursts, duplicate Drive files, cold-start process death mid-onboarding, and dual-cloud disconnect provider auto-alignment.
3. **Determinism & Multi-Run Verification**:
   - Re-run `cargo test --workspace` at least twice when touching concurrency, file locking, watchers, or sync state machines to verify zero flakiness.
   - Never touch real `%LOCALAPPDATA%` / `%APPDATA%` paths in automated tests (`tempfile::tempdir()` only).
   - Always report verification honestly with **Root cause**, **Changed files**, and **Remaining gaps**.
