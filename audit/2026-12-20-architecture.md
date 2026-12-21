---
date: 2026-12-20
commit: b903347
kind: architecture
tool: fennec
model: qwen4-35b-a3b
scope: whole repository (src-tauri Rust core, src Svelte frontend, docs, gate)
verdict: usable with listed gaps
---

# Architecture audit

mynotes is a small, cleanly layered Tauri 2 notepad: the Rust core keeps domain
logic (storage, images) free of UI and transport, the command adapters are thin,
tests assert the guards SECURITY.md names, and the whole gate passes (cargo test
40, vitest 72, clippy `-D warnings`, fmt, svelte-check, gitleaks). Three things
matter most: a documented user-facing feature — exporting a mind map as PNG — is
unreachable dead code contradicted by three docs (DOC-WRONG); startup runs an
N+1 image-reference scan that delays first paint against the <500 ms cold-start
target; and `app.css` holds 880 lines across eight-plus responsibilities while the
project's own convention splits CSS by area. Verdict: **usable with listed gaps**.
The security report ([2026-12-20-security.md](2026-12-20-security.md)) reaches the
same verdict: "usable with listed gaps", with one PAINFUL finding (mind-map node
fields reach MindElixir unsanitized; contained by the CSP, needs an out-of-band
data-directory write).

## Scores (0-5)

| Axis | Score | Evidence |
|---|---|---|
| Structure | 5 | Domain (`storage`, `images`) free of UI/transport; adapters thin; `lib.rs` composition root; dependencies point inward (backend pass). |
| Modularity | 3 | `app.css` 880 lines, several responsibilities vs the per-area convention (finding 3). `storage.rs` 994 lines read and judged cohesive (~484 code + ~510 tests, one `Store`): no split warranted. |
| Reuse | 4 | jscpd: 0.4 %; two MINOR clones (findings 8, 9); the `storage.rs:246/260` clone (9 lines) is under threshold. |
| Simplicity | 5 | No findings; the dead `export.rs` module is counted under Design conformity (finding 1). |
| Readability | 5 | Domain names; comments state reasons (`lib.rs:37,44-45`, `shell.rs:9,33-34`, `workspace.svelte.ts:187,214-215`). |
| Evolvability | 5 | `Kind` is a closed two-variant enum with one match each plus a DB `CHECK`; no switch sprawl; no hard-coded environment values beyond the documented update URL. |
| Security | 3 | Verdict of [2026-12-20-security.md](2026-12-20-security.md): usable with listed gaps; one PAINFUL finding (mind-map field pass-through). |
| Performance | 3 | N+1 image-reference scan on the startup path (finding 2); `list_notes` unbounded, unconfirmed (finding 4). |
| Design conformity | 2 | PNG export documented in three places but unreachable (finding 1, DOC-WRONG). The VERIFICATION.md light-architecture and mind-map lazy-load claims both verify against the code. |
| Frontend components and styling | 4 | Worst MINOR: incomplete API client (finding 5), undefined `--danger` token + hard-coded close red (finding 6), icon stroke inconsistency vs DESIGN.md (finding 7), QuickSwitcher ARIA (finding 10). Components are small and single-job; `.sheet`/`.tool`/`.item` primitives shared; native `<dialog>` throughout. |
| Tests and gate | 5 | Gate passes (see Metrics); spot-checked guards (search quoting, image sniff, export sanitize, data remanence, lock trigger) all assert the named behavior; dialog-driven commands honestly documented as untested. |

## Metrics

`measure.py` (55 files measured):

- Oversized: `src-tauri/src/storage.rs` 994 (code cap 400) — read, cohesive, no action;
  `src/app.css` 880 (style cap 300) — finding 3; `src/lib/MindMapEditor.svelte` 444
  (style cap 300) — read, one cohesive job (MindElixir bridge), no action;
  `scripts/screenshot-mock.js` 448 (code cap 400) — dev script, out of app scope, not audited.
- Duplication: 0.4 % (jscpd, 38 lines). Top clones: `app.css:22`/`app.css:41` (17 lines,
  dark tokens — finding 9), `app.css:562`/`app.css:679` (12 lines, mini buttons — finding 8),
  `storage.rs:246`/`storage.rs:260` (9 lines, `purge_trash` branches — under threshold).
- Catch-all names: none. Complexity: skipped (lizard not installed).
- Gate, run on this machine 2026-12-20: `just test` ✓ (cargo test 40/40, vitest 72/72);
  `just lint` ✓ (cargo fmt --check, cargo clippy --all-targets -D warnings, svelte-check
  0 errors 0 warnings); `gitleaks git` ✓ (90 commits, no leaks). `cargo audit` not run
  (advisory DB unreachable offline).

## Findings

### Finding 1: Wire up or remove the unreachable PNG export
- Severity: DOC-WRONG
- Axis: 9 (Design conformity)
- Requirement: A1
- Where: `src-tauri/src/export.rs:4`, `src-tauri/src/lib.rs:138`, `src/lib/workspace.svelte.ts:31`, `src/lib/DocEditor.svelte:191`, `src/lib/MindMapEditor.svelte:177-209`, `src/lib/AppMenu.svelte:81`, `README.md:78`, `PRODUCT.md:30`, `docs/index.html:63`
- Evidence: `export_file` is registered (`lib.rs:138`) but a repo-wide grep for `export_file|exportFile|x-file-name|x-file-ext` finds no caller and no code sending the required headers. `NoteActions.exportPng` is optional (`workspace.svelte.ts:31`); neither editor provides it (both set `{copyMarkdown, saveAs, focus}`), so the `{#if actions.exportPng}` menu item never renders. README, PRODUCT.md and docs/index.html all state the feature exists. Verified by opening each cited line.
- Problem: A user-facing feature ("exports a mind map as PNG") is documented in three places but cannot be reached. The whole `export.rs` module (144 lines) plus its 6 tests and the SECURITY.md "export file names" guard exist only for this dead command. AGENTS.md forbids dead code in a delivered change; the docs contradict the code.
- Fix: Decide with the maintainer: either implement it (provide `exportPng` in `MindMapEditor.svelte` calling `export_file` with the `x-file-name`/`x-file-ext` headers) or delete `export.rs`, its registration, the `exportPng` field, the gated menu item, the three doc claims and the SECURITY.md guard row. One change resolves both the dead code and the wrong docs.

### Finding 2: Batch the startup image-reference check
- Severity: PAINFUL
- Axis: 8 (Performance)
- Requirement: A1
- Where: `src-tauri/src/lib.rs:46-48`, `src-tauri/src/images.rs:108`, `src-tauri/src/storage.rs:377-383`
- Evidence: Startup calls `images::prune(..., |name| store.is_referenced(name))`; `prune` calls `is_referenced` once per stored image file; `is_referenced` runs `SELECT EXISTS(SELECT 1 FROM notes WHERE instr(content, ?1) > 0)` — a full scan of every note's content per image. It runs in `setup()` before the frontend loads, and the window stays hidden until the frontend calls `app_ready`, so it delays first paint. Verified by opening each cited line.
- Problem: Cost is O(image files × notes × content length) on every launch. Images are hash-deduplicated but accumulate (one screenshot/day ≈ 365 files/year); against a few hundred notes of rich-text content this is hundreds of MB to GBs of `instr` scanning per start, against PRODUCT.md's "instant beats featureful" and the <500 ms cold-start target (VERIFICATION.md measures 324 ms median on an empty-ish profile).
- Fix: Read all note content once (`SELECT content FROM notes`), extract referenced `<64-hex>.<ext>` names into a `HashSet` in Rust, and prune against that set — O(notes + images). The same batched set can back the purge path (`commands.rs:33`), the second caller of `is_referenced`.

### Finding 3: Split app.css by area
- Severity: PAINFUL
- Axis: 2 (Modularity)
- Requirement: T8
- Where: `src/app.css:1-880` (sections: tokens 1-89, titlebar 90-218, toast 219-268, editor content 269-500, empty state 502-540, kbd 541-560, code-block preview 562-624, dialog sheets 625-733, find bar 806-880)
- Evidence: 880 lines, 2.9× the 300-line style cap, spanning eight-plus responsibilities. The project's own convention splits CSS by area: `sidebar.css` (rail + notes list), `settings.css`, `editor/editor.css` — yet editor content styles (`.doc`, `.tiptap`, `.code-block`, `.md-preview`, `.find-bar`, `.find-match`) and dialog/menu surfaces (`.sheet*`, `.menu`, `.empty`) live in the global file. Verified by reading the file's sections.
- Problem: A global stylesheet that mixes chrome, editor typography, dialog surfaces and the find bar is a god file whatever its size: a change to the editor or a dialog ripples through the file everything imports.
- Fix: Move editor-related rules (`.doc`, `.tiptap`, `.code-block`/`.code-lang`/`.code-toggle`/`.code-copy`, `.md-preview`, `.find-bar`, `.find-match`, `.find-current`) into `src/lib/editor/editor.css`; move floating surfaces (`.sheet*`, `.menu`, `.empty`, `.toast`?) into a new `src/lib/dialogs.css`; keep tokens and chrome (titlebar, winctl, empty state, kbd) in `app.css`. Pure CSS moves; verify by hand in both themes.

### Finding 4: Cap or paginate the notes list (unconfirmed)
- Severity: MINOR
- Axis: 8 (Performance)
- Requirement: A1
- Where: `src-tauri/src/storage.rs:290-300`
- Evidence: `list_notes` has no `LIMIT` (contrast `search`, which caps at 50 at `storage.rs:315`). It is called on startup (`workspace.svelte.ts:56`) and on structural changes (`refreshNotes`), not per keystroke. No measurement of a large collection was run; the UI renders at most 200 rows (`NotesList.svelte:16`).
- Problem: Unbounded result on user-growable data; a backend cap alone would hide notes without UI pagination.
- Fix: Only worth it if users report large collections — add `LIMIT` plus UI pagination/virtualization together. Unconfirmed: no hot-path measurement.

### Finding 5: Route the remaining commands through api.ts
- Severity: MINOR
- Axis: 10 (Frontend components and styling — "one API client, typed responses")
- Requirement: A1
- Where: `src/lib/api.ts`, `src/lib/updates.svelte.ts:28`, `src/lib/editor/paste.ts:9`, `src-tauri/src/updater.rs:5-8`
- Evidence: `api.ts` is the typed backend client but omits `save_image`, `check_update`, `install_update`; those are called by raw `invoke` with inline shapes — `updates.svelte.ts:28` re-declares `{ version: string; installed: boolean } | null`, duplicating the Rust `UpdateInfo`; `paste.ts:9` calls `save_image` directly.
- Problem: The backend's UI-facing contract is split between one typed client and ad-hoc invokes; the duplicated `UpdateInfo` shape can drift from the Rust struct silently.
- Fix: Add the three wrappers to `api.ts` (including an `UpdateInfo` type) and import them in `updates.svelte.ts`/`paste.ts`.

### Finding 6: Define the --danger token and the close-button red
- Severity: MINOR
- Axis: 10 (Frontend components and styling)
- Requirement: A1
- Where: `src/app.css:603,693-694,719-722` (`var(--danger, #c4314b)`), `src/app.css:157-160` (`.winctl .close:hover { background: #c42b1c; color: #fff; }`)
- Evidence: `--danger` is never defined in any stylesheet (grep for `--danger:` returns nothing), so `var(--danger, #c4314b)` always falls back — a hard-coded color wearing a token's clothing. The close-button hover red `#c42b1c`/`#fff` is hard-coded and absent from the DESIGN.md token table.
- Problem: Two hard-coded colors outside the token system; the `var(--danger, …)` pattern misleads a reader into thinking a token exists.
- Fix: Define `--danger` in both theme blocks and add it to the DESIGN.md table (or drop the `var()` wrapper and inline `#c4314b`); add a `--close` token for the Windows close red or document it as the one deliberate exception (PRODUCT.md: Windows conventions first).

### Finding 7: Standardize the icon stroke width
- Severity: MINOR
- Axis: 10 (Frontend components and styling)
- Requirement: A1
- Where: `src/lib/KindIcon.svelte:10,12` (1.75), `src/lib/WindowControls.svelte:13,16,19` (1.25), `src/lib/Rail.svelte:30` (custom svg, 2), all other lucide icons (default 2); DESIGN.md "Icons: inline SVG, 16px, 1.5px stroke, currentColor"
- Evidence: DESIGN.md declares a 1.5px stroke; the code uses 1.25, 1.75 and 2 — none is 1.5. Lowered from DOC-WRONG to MINOR with reason: a cosmetic spec value with no functional impact; the doc's intent (thin, consistent stroke) is what matters.
- Problem: One styling system, three stroke weights; the design doc matches none of them.
- Fix: Pick one value (1.5 per the doc, or accept the current variation and update the doc), apply it consistently (a shared icon wrapper or a CSS `stroke-width` rule on `.tool`/`.item` svg), and align DESIGN.md.

### Finding 8: Share the mini-button style
- Severity: MINOR
- Axis: 3 (Reuse)
- Requirement: T8
- Where: `src/app.css:562-575` (`.code-lang`, `.code-toggle`, `.code-copy`) vs `src/app.css:679-691` (`.sheet-btn`)
- Evidence: jscpd clone, 12 lines: identical 22px-height, 8px-padding, 12px-font, `--line` border, 6px radius, `--chrome` background, `--muted` color, hover-to-`--text`.
- Problem: The same mini-button concept is copy-pasted in two places within one file.
- Fix: Extract a shared `.mini-btn` class (or compose both selectors onto one rule block) and use it in the code-block toolbar and the dialog footers.

### Finding 9: Resolve the dark-token duplication (documented trade-off)
- Severity: MINOR
- Axis: 3 (Reuse)
- Requirement: T8
- Where: `src/app.css:22-41` (`:root[data-theme='dark']`) vs `src/app.css:40-59` (`@media (prefers-color-scheme: dark)`)
- Evidence: jscpd clone, 17 lines: the full dark token set written twice. Intentional: `theme.svelte.ts:24-29` sets no attribute for "system" so the CSS media query follows Windows live.
- Problem: 13 tokens × 2 blocks; a token change must be made twice or the themes drift.
- Fix: Either keep the duplication (the comment documents the intent — acceptable) or have `theme.svelte.ts` listen to `matchMedia('(prefers-color-scheme: dark)')` and set `data-theme`, collapsing to one block. The JS listener trades CSS duplication for a listener; both are valid.

### Finding 10: Complete the QuickSwitcher combobox semantics
- Severity: MINOR
- Axis: 10 (Frontend components and styling — accessibility basics)
- Requirement: A1
- Where: `src/lib/QuickSwitcher.svelte:52-77` (input), `:80-100` (listbox/options)
- Evidence: The results use `role="listbox"`/`role="option"` with `aria-selected`, and a `svelte-ignore` comment claims "combobox pattern", but the input carries no `role="combobox"`, `aria-controls` or `aria-activedescendant`; arrow-key selection is invisible to assistive tech.
- Problem: A screen-reader user cannot hear which option is highlighted while arrowing.
- Fix: Add `role="combobox"`, `aria-controls` and `aria-activedescendant` (with ids on the options), or simplify to a plain list with roving tabindex and drop the listbox roles.

## Remediation plan

| # | Action | Findings | Effort (S/M/L) | Risk |
|---|---|---|---|---|
| 1 | Sanitize mind-map node fields in `parseMindmap` (strip `dangerouslySetInnerHTML`/`style`, `safeHref` on `hyperLink`) + test | security report, finding 1 | S | Low |
| 2 | Decide the PNG export: wire it up (`exportPng` in `MindMapEditor.svelte` calling `export_file`) or remove `export.rs`, its registration, the `exportPng` field, the gated menu item, the three doc claims and the SECURITY.md guard row — maintainer decision | 1 | M | Low (removal) / Medium (implementation) |
| 3 | Batch the image-reference check: read note contents once into a `HashSet` at startup and after purge | 2 | S | Low |
| 4 | Split `app.css`: editor rules → `editor/editor.css`, floating surfaces → `lib/dialogs.css`, keep tokens + chrome | 3 | M | Low |
| 5 | Define `--danger` in both theme blocks (+ DESIGN.md table) or drop the wrapper; add a `--close` token for the close red | 6 | S | Low |
| 6 | Standardize the icon stroke to one value and align DESIGN.md | 7 | S | Low |
| 7 | Extract a shared `.mini-btn` class for the code toolbar and dialog footers | 8 | S | Low |
| 8 | Route `save_image`/`check_update`/`install_update` through `api.ts` with a shared `UpdateInfo` type | 5 | S | Low |
| 9 | Complete the QuickSwitcher combobox ARIA (or simplify to roving tabindex) | 10 | S | Low |
| 10 | Dark tokens: `matchMedia` listener in `theme.svelte.ts` collapses the duplicate block, or keep as documented | 9 | S | Low |
| 11 | `list_notes` `LIMIT` + UI pagination — only if large collections are reported | 4 | M | — (deferred, unconfirmed) |

## Since last audit

First architecture audit: `audit/` holds no previous `*-architecture.md`
(`status.json` records a vibecheck convention pass on 2026-11-20, not an
architecture audit).

## Decisions

| # | Decision | Commit or reason |
|---|---|---|