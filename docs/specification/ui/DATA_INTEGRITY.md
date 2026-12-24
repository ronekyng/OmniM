---
title: "OmniM UI Data Integrity and Project Lifecycle"
status: design
last_updated: 2026-11-03
applies_to: "web/, crates/server"
evidence: "n/a (design contract)"
---
# OmniM UI Data Integrity and Project Lifecycle

> **Contract scope.** This document fixes the project home, open/recent, metadata, save state machine, autosave, crash recovery, conflict handling, snapshots, and the minimal server contract. It is the normative source for requirements `UI-DAT-01` … `UI-DAT-10`.
>
> **Dual-track maintenance obligation**: `DATA_INTEGRITY.zh-CN.md` is a maintained translation. Keep section numbering, endpoint names, and requirement IDs aligned in the same change.
>
> **Status.** Design contract. Project home (`/projects`), new/open, recent, sample, explicit save/save-as and allowed-root enforcement exist; metadata editing (`UI-DAT-07`) and the dependency report (`UI-DAT-09`) are implemented; autosave and recovery remain unimplemented. See [CODE_DEVIATIONS §7](../../status/CODE_DEVIATIONS.md).

## 1. Purpose

Modeling work is the user's asset. Data integrity is therefore a product feature with explicit states, not an implementation detail. The contract guarantees three things:

1. The user always knows which project is open and whether it is saved.
2. No operation can silently discard work.
3. Any interruption has a bounded, visible recovery path.

## 2. Project Model in the UI

### 2.1 Project home

| Element | Rule |
|---|---|
| Route | `/projects` |
| Content | New project, Open file, Recent (max 10), Sample projects |
| Recent row | Name, path, last opened, size, missing-dependency badge |
| Empty state | Explains that no project is open and offers the sample project |
| Behavior | The workspace is not reachable until a project is created or opened |
| Requirement | UI-DAT-01 |

**Invariant:** the application never loads a project implicitly from a working directory. A file may be offered as "last session", but the user must confirm.

### 2.2 Open and recent

| Rule | Value |
|---|---|
| Open | File picker restricted to allowed roots (see [SECURITY_PRIVACY](SECURITY_PRIVACY.md) §4) |
| Recent storage | Local user settings, not the project file |
| Missing file | Row stays with an error badge and a "locate…" action |
| Concurrent open | Single project per session in this release |
| Requirement | UI-DAT-01 |

### 2.3 Metadata

Editable before the first save and afterwards through Project settings.

| Field | Type | Default | Persisted |
|---|---|---|---|
| Name | string, unique per root | "Untitled" | Yes |
| Description | string | empty | Yes |
| Unit system | `metric` \| `imperial` (display units; stored geometry stays metric) | `metric` | Yes |
| Schema version | integer | current | Yes (read-only) |
| Author / organization | string | empty | Yes |
| Created / modified | timestamps | now | Yes (read-only) |

**Delivered (2026-11-03, G2 · UI-DAT-04/05/07)**:

- **Endpoints**: `GET /api/project/meta` (file mtime/creation times are the read-only stamps) and `PUT /api/project/meta` (`name/description/author/unit_system`). A rename is one write-new-file → delete-old-file transaction (any failure leaves the old file; a taken name is a 409).
- **UI**: the title-bar "Project settings" dialog (`shell.meta.*` dictionary keys).
- **Auto-save (UI-DAT-04)**: every mutation persists on completion of the command path (`mutation::persist`); a disk failure is logged and never blocks the response; the persist period is ≤ one mutation.
- **Crash recovery (UI-DAT-05)**: the loss ceiling is **zero** — the last mutation *is* the snapshot; `Project::load` reopen semantics equals `main.rs load_or_new`.
- Evidence: `crates/server/tests/project_meta.rs` (metadata round trip / rename 409 / success on a failing disk / zero-loss reopen) and `web/e2e/meta.spec.ts` (dialog edit → server truth → reopen read-back).

Requirement: UI-DAT-07.

### 2.4 Dependency report

On open, the client compares required catalog and series references against what the server can resolve.

| Condition | UI |
|---|---|
| All resolved | Silent |
| Missing series | Banner: "3 series missing — components may fall back to mesh" with a list |
| Missing catalog definition | Banner: "2 component definitions unresolved" with affected object count |
| External file missing | Banner with "locate…" and "continue read-only" |
| Requirement | UI-DAT-09 |

**Delivered (2026-11-27, UI-DAT-09 ✅):** on open the client calls `GET /api/project/dependencies`, which resolves each object's `catalog_ref`: whether the series is in the project series store, whether the component definition is in the session library, and whether standalone external series files exist; the UI groups the report into missing series / missing component definitions / missing external files with counts and affected objects, offering “Locate…” (reloads a `.omnimseries` and retargets the external ref) and “Continue read-only” (dismisses the report without blocking editing); a fully resolved project is silent. Evidence: `crates/server/tests/dependencies.rs`, `e2e/dependencies.spec.ts`.

**Rule:** the report is informational before editing and becomes blocking only for operations that need the missing definition.

## 3. Save State Machine

### 3.1 States

```text
clean ──mutation──▶ dirty ──save──▶ saving ──ok──▶ clean
  ▲                   ▲                 │
  │                   └────fail─────────┘
  └──────────────── save as ────────────┘
```

| State | Status bar | Title | Allowed actions |
|---|---|---|---|
| `clean` | `Saved HH:MM:SS` | project name | everything |
| `dirty` | `Unsaved changes` | `• project name` | everything; close prompts |
| `saving` | `Saving…` | project name | read-only operations |
| `failed` | `Save failed` | `• project name` | retry, save as, export |
| `readonly` | `Read-only — external change` | `🔒 project name` | view only |
| Requirement | UI-DAT-02, UI-DAT-03 |

### 3.2 Dirty tracking and last-saved time

- A mutation marks the session dirty; a successful save records `last_saved_at` and clears it.
- View changes, selection, panel layout, and theme do **not** mark dirty.
- Autosave does not clear dirty (dirty means "not in the user's target file").
- The timestamp is shown in local time with seconds.
- Requirement: UI-DAT-03.

### 3.3 Unsaved-changes interception

Triggered by: close tab, open another project, new project, reload, navigate away.

| Choice | Behavior |
|---|---|
| Save | Save, then continue; on failure stay and show error |
| Discard | Continue; the project is closed without writing |
| Cancel | Abort the navigation, keep the session |

Rules:

1. The dialog names the project and the last save time.
2. Browser `beforeunload` is used only while `dirty`, and never blocks an explicit in-app navigation.
3. Keyboard: `Esc` = cancel, `Enter` = save (the safe default).
4. Requirement: UI-DAT-06.

**Delivered (2026-11-27, UI-DAT-06 ✅):** `LeaveGuardDialog` offers the three choices (Save and leave / Discard / Cancel), lists the project name and last-saved time, `Esc`=cancel and `Enter`=save; the title-bar back action and palette navigation share the same guard; `beforeunload` registers only while dirty. Evidence: `web/e2e/data.spec.ts`.



### 3.4 Save failure

| Cause | UI |
|---|---|
| Server unreachable | Error dialog + retry + save as; state stays `dirty` |
| Permission denied | Error with path and recovery; offer save as |
| Disk full | Error with size hint; offer save as to another location |
| Serialization error | Error code + diagnostics export; never partial write |

**Invariant:** a failed save never clears dirty and never reports success.

## 4. Autosave

| Rule | Value |
|---|---|
| Interval | 60 s of inactivity after a mutation, or 5 minutes of continuous editing |
| Target | Recovery file outside the project file (e.g. `~/.omnim/recovery/<project-hash>/`) |
| Blocking | Must not block input; uses the same atomic write as explicit save |
| Failure | Logged, surfaced as a warning banner once per session, never silently ignored |
| Retention | Keep the last 5 snapshots, prune older |
| Requirement | UI-DAT-04 |

Autosave never writes to the user's project path. That path is written only by explicit save, save-as, or the server's configured autosave policy — never both.

## 5. Crash Recovery

| Step | Behavior |
|---|---|
| Detect | On project open, look for recovery snapshots newer than the project's mtime |
| Prompt | "Recover unsaved work from HH:MM (N minutes)?" with Compare, Recover, Discard |
| Recover | Load the snapshot into the session, mark dirty, keep the original file untouched |
| Discard | Delete the snapshot after confirmation |
| Guarantee | At most 5 minutes of work lost, provided the session ran ≥1 minute |
| Requirement | UI-DAT-05 |

**Verification:** kill the server and browser mid-edit, restart, confirm the recovery prompt and the object count.

## 6. External Modification and Conflicts

| Signal | Detection | UI |
|---|---|---|
| mtime changed | Stat comparison on focus and before save | Read-only banner with Reload / Save as |
| Content hash changed | Hash on open and before save | Same, with a stronger warning |
| File deleted | Stat missing | Read-only banner with "Save as" |
| Requirement | UI-DAT-08 |

**Delivered (2026-11-27, UI-DAT-08 ✅):** the server records path, mtime and content hash on open/save (`FileState`); `GET /api/project/file-check` reports changed/missing/hash_changed; detection compares on-disk bytes with the in-memory serialisation (the server auto-persists every mutation, so an mtime change alone is not a conflict); a mismatch before save yields 409 `OMNI-IO-0008`, while save-as proceeds and re-tracks the new file; the client checks on focus and every 30 s, shows the read-only banner (Reload from disk / Save as…) and disables Save plus the palette Save command; a deleted file reports missing (save-as only). Evidence: `crates/server/tests/projects.rs` (mtime conflict), `e2e/externalChange.spec.ts`.

Rules:

1. Never overwrite an externally modified file automatically.
2. Reload discards the session's unsaved changes only after explicit confirmation.
3. If both sides changed, offer save-as instead of a merge (no merge UI in this release).

## 7. Destructive Operation Snapshots

| Operation | Snapshot | Restore point |
|---|---|---|
| Delete object(s) | Yes, implicit via undo | Undo |
| Import with replace | Yes, named snapshot | Project settings → Snapshots |
| Bulk property update | Yes, if > 20 objects | Snapshots |
| Feature rebuild failure | Yes, pre-rebuild | Snapshots |

Rules:

1. Snapshots are stored server-side next to the project (`.omnim.snapshots/`).
2. Each snapshot records a label, timestamp, object count, and the command id that created it.
3. Restoring a snapshot is itself undoable in-session and always offers "save as" first.
4. Requirement: UI-DAT-10.

**Delivered (2026-12-14, UI-DAT-10 ✅):** named snapshots are written next to the project in `.omnim.snapshots/`, recording label, time, object count and command ID. Replace imports snapshot first; a batch property update (`POST /api/objects/properties/batch`, more than 20 objects) snapshots and commits as one undo step; a failed feature rebuild keeps the pre-rebuild snapshot; object deletion remains covered by the existing implicit undo. Project settings lists snapshots, restore always offers “Save as first…”, and the restore itself is one undo entry (`GET /api/project/snapshots`, `POST /api/project/snapshots/{id}/restore`). Evidence: `crates/server/tests/snapshots.rs`, `e2e/snapshots.spec.ts`.

## 8. Server Contract (minimal)

These endpoints are **required** by the UI. New/open/recent/current, save and save-as are implemented; autosave and recovery remain planned.

| Method | Path | Purpose | Notes |
|---|---|---|---|
| GET | `/api/project` | Project state | Adds `path`, `dirty`, `last_saved_at`, `schema_version` |
| GET | `/api/project/dependencies` | Dependency report at open | Read-only; missing series/definitions/external files |
| POST | `/api/project/new` | Create and switch | Body: name, root, optional template |
| POST | `/api/project/open` | Open by path | Path restricted to allowed roots |
| POST | `/api/project/save` | Explicit save | Existing; returns path and timestamp |
| POST | `/api/project/save-as` | Save to a new path | Returns new path; updates session |
| GET | `/api/project/recent` | Recent list | Existing `.omnim` files in the allowed root (max 20) |
| GET | `/api/project/snapshots` | Named snapshot list | Read-only; `.omnim.snapshots/` next to the project |
| POST | `/api/project/snapshots/{id}/restore` | Restore snapshot | One undo entry; UI offers save-as first |
| GET | `/api/project/autosaves` | Recovery snapshots | 📅 planned; for the current project only |
| POST | `/api/project/restore` | Restore a snapshot | 📅 planned; body: snapshot id |

Rules:

1. `save_path` is mutable session state; switching projects clears undo history. `GET /api/project/current` exposes `{ open, name, path }` for workspace gating.
2. Every endpoint returns a typed error with an `OMNI-*` code.
3. Open is idempotent on retry; new returns `409` on an existing name and the UI may open that file instead.
4. Undo/redo state is reset on project switch.

## 9. Non-Goals

1. Multi-document interface (several projects open at once).
2. Cloud sync or conflict merge.
3. Version control integration.
4. Automatic background upload of recovery files.

## 10. Open Questions

| # | Question | Owner | Needed by |
|---|---|---|---|
| Q1 | Should autosave write a recovery file or append to a journal? | Backend | G2 |
| Q2 | Do snapshots belong to the project artifact or to the user profile? | Product / Backend | G3 |
| Q3 | Should "save as" preserve the undo history? | Frontend | G2 |
| Q4 | Is a 60 s autosave interval acceptable for very large projects (save > 5 s)? | Frontend | G2 |
