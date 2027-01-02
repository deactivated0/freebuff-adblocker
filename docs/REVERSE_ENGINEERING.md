# Freebuff Terminal: Reverse Engineering & Binary Patching Architecture

This document describes the architectural analysis, binary structures, and patch engineering implemented in `freebuff-adblocker` for the Freebuff Terminal on Linux x86_64.

---

## 1. Executable Format & Runtime Mechanics

### Target Executable
- **Target Path:** `~/.config/manicode/freebuff`
- **Target Architecture:** ELF 64-bit LSB (x86-64)
- **Target Size:** Version-specific (e.g., 138,442,880 bytes in v0.2.36; 138,721,408 bytes in v0.2.38; 138,795,136 bytes in v0.2.39 `linux-x64`; 137,840,768 bytes in v0.2.39 `linux-x64-baseline`; 138,848,384 bytes in v0.2.40 `linux-x64`)
- **Engine:** Standalone Bun runtime embedding a bundled virtual asset filesystem (`bunfs`).

### Bun Executable & Version-Resilient Matching
Bun single-file executables combine native machine code with an embedded bundle archive and an end-of-file trailer (`\n---- Bun! ----\n`). The trailer encodes fixed byte offsets into the executable:
- **Size Invariance:** Any shift in file size alters trailer alignment, which breaks bunfs asset lookup and causes Bun to drop to its default command-line interface instead of running the terminal application. All byte replacements must be identical in length to the original signature (`orig.len() == repl.len()`).
- **Structural Anchor Matching:** Across Freebuff releases (v0.2.36 → v0.2.38 → v0.2.39+), minified identifier names rotate while surrounding JS structures and string literals stay constant. `freebuff-patcher` uses SIMD-accelerated literal anchor searches combined with bounded identifier captures (`[A-Za-z0-9_$]{1..=8}`) and tagged comment padding so patches remain valid across minor version bumps.
- **Version-Scoped Removals:** In v0.2.39, Freebuff removed legacy Codebuff dual-mode switches (`adsEnabled` and `isFreeMode`, surfaces 01–03 and 07). The scanner automatically marks those 4 legacy checks as `NotApplicable` on binaries lacking `adsEnabled`/`isFreeMode` while still requiring all 15 active core/UI/network/hook patches to match uniquely.
- **Syntax Integrity:** Minified JavaScript bundles frequently chain component declarations with comma operators inside `var` statements. Modifying functions within expressions requires valid `var` bindings (e.g., `fn=()=>null,fn_=(/*...*/)=>`) so strict-mode JS parsing succeeds without errors.

---

## 2. Identified Advertisement Surfaces

Analytical inspection of the bundled code identified 26 discrete surfaces where promotional content, partner deals, surveys, attribution guidance, ad hooks, or ad/survey telemetry endpoints were integrated.

### Surface Breakdown

1. **Global Ad State (`uJ`):**
   - **Component:** Global settings evaluation.
   - **Function:** Determines whether advertisements should be active based on user subscription status.
   - **Patch Effect:** Evaluates to inactive globally, disabling the base advertising flag.

2. **Deactivation Policy Gate (`yyA`):**
   - **Component:** Settings enforcement logic.
   - **Function:** Rejects user attempts to turn off advertisements while in the free tier.
   - **Patch Effect:** Suppresses the rejection logic, allowing configuration updates to disable ad rendering.

3. **Default Preferences State (`yRA`):**
   - **Component:** Initial settings template.
   - **Function:** Initializes the runtime environment with active ad flags.
   - **Patch Effect:** Sets default runtime state to ad-disabled.

4. **Central Ad Telemetry & Network Dispatcher (`hY`):**
   - **Component:** Network request handler.
   - **Function:** Dispatches outbound HTTP requests to ad servers to retrieve promotional assets.
   - **Patch Effect:** Returns an immediate empty response, eliminating outbound ad-related network traffic.

5. **Remote Policy & Dock Arming (`iaL`):**
   - **Component:** Policy synchronization.
   - **Function:** Fetches remote server configurations for sponsored task docks.
   - **Patch Effect:** Returns a local static control response without initiating network calls.

6. **Promotional Dock UI (`fzL`):**
   - **Component:** Persistent terminal dock banner.
   - **Function:** Renders a visual promotional banner inside the terminal frame.
   - **Patch Effect:** Replaced with a null component, rendering nothing in the UI hierarchy.

7. **Composer & Inline Response Gate (`dRL`):**
   - **Component:** Conversational assistant output filter.
   - **Function:** Injects promotional notices below assistant responses and within the prompt composer.
   - **Patch Effect:** Enforces output suppression regardless of terminal dimensions or operational modes.

8. **Modal Splash Banner (`IcA`):**
   - **Component:** Startup splash dialog.
   - **Function:** Displays modal promotional overlays upon terminal startup.
   - **Patch Effect:** Converted into a no-op null renderer.

9. **Statusline Promotional Display (`obA`):**
   - **Component:** Bottom status bar overlay.
   - **Function:** Displays dynamic sponsored partner messages and links in the terminal statusline.
   - **Patch Effect:** Converted into a no-op null renderer.

10. **Display Ad Active Registry (`vkH`):**
    - **Component:** Surface registration check.
    - **Function:** Verifies whether given ad placements are currently enabled in the client registry.
    - **Patch Effect:** Returns false for all placement queries.

11. **Sponsored Survey Handler (`FA$`):**
    - **Component:** Interactive questionnaire system.
    - **Function:** Injects sponsored survey prompts into the terminal workflow.
    - **Patch Effect:** Returns null immediately, preventing survey instantiation.

12. **Slash Command Menu Recommendations (`r0$`):**
    - **Component:** Command autocomplete menu.
    - **Function:** Injects sponsored partner items into slash command suggestions.
    - **Patch Effect:** Preserves normal autocomplete while omitting injected promotional items.

13. **Sponsored Task Proposals (`BJ`):**
    - **Component:** Task dock classifier.
    - **Function:** Categorizes partner task items for presentation in the workflow dock.
    - **Patch Effect:** Evaluates false for sponsored proposals.

14. **Developer Profile Surveys (`MA$`):**
    - **Component:** Developer profile questionnaire builder (`profile-survey-machine.ts`).
    - **Function:** Builds multi-step developer questionnaires (such as "Who pays for your dev tools?").
    - **Patch Effect:** Returns null immediately, preventing developer survey object instantiation and blocking state transition to asking mode.

15. **Survey Box UI Component (`_1$` / `iM$`):**
    - **Component:** Survey box presentation container (`profile-survey-box.tsx`).
    - **Function:** Renders the survey questionnaire box with choice options and step indicators in the terminal layout.
    - **Patch Effect:** Evaluates to a null component (`()=>null`), preventing visual rendering of any survey containers.

16. **Card, Inline & Link Ad Renderer (`b0H` / `p1H`):**
    - **Component:** Core advertisement card and inline box renderer.
    - **Function:** Renders bordered promotional cards (`Ad [Report N]`, headline, description, CTA link) used inside inline assistant responses, control-arm docks, and card fallbacks.
    - **Patch Effect:** Replaced with a `var`-safe null renderer (`fn=()=>null,fn_=(/*c16...*/)=>`), eliminating all card, inline, and link ad boxes.

17. **Bottom Dock Ad Wrapper (`BeA` / `I$$` / `TE$`):**
    - **Component:** Persistent dock ad wrapper.
    - **Function:** Dispatches bottom dock ad rendering between the `"control"` arm (card renderer) and `"expandable"` arm (dock panel).
    - **Patch Effect:** Replaced with a `var`-safe null renderer (`fn=()=>null,fn_=(/*w17...*/)=>`), short-circuiting the entire bottom ad slot across every arm.

18. **Master `useAds` Hook Dispatcher (`$kA` / `kL$`):**
    - **Component:** Central React ad hook (`useAds`).
    - **Function:** Manages initial ad fetching, 60-second ad rotation timers, deferred inline response ad queues, and returned dock/response ad state.
    - **Patch Effect:** Forces `enabled`, `forceStart`, and `inline` flags to `false` inside the hook initializer while keeping React hook call ordering intact, shutting off all fetches, timers, and state outputs at the source.

19. **Partner Ad Line Component (`Z1H` / `UUH`):**
    - **Component:** Partner ad banner (`partner-ad-line.tsx`).
    - **Function:** Renders clickable partner promotions above composer inputs and inside slash command suggestion rows.
    - **Patch Effect:** Replaced with a `var`-safe null renderer (`fn=()=>null,fn_=(/*p19...*/)=>`).

20. **Commit Attribution Guidance (`wMA`):**
    - **Component:** Terminal command tool description builder.
    - **Function:** Conditionally appends `Generated with Codebuff` / `Co-Authored-By` git commit attribution guidance.
    - **Patch Effect:** Always selects the no-attribution branch (`nh$`), removing promotional commit footer text.

21. **Sponsored Proposal Polling Fetch (`viA` / `awA`):**
    - **Component:** Sponsored proposal API client (`sponsored-proposal-api.ts`).
    - **Function:** Polls `GET /api/v1/ads/proposal` every 30 seconds for sponsored task offers.
    - **Patch Effect:** Returns `{status:"absent"}` immediately before any network call fires.

22. **Survey Startup Loader (`OA$` / `eM$`):**
    - **Component:** Profile/sponsored survey store initializer (`profile-survey-store.ts`).
    - **Function:** Fetches `GET /api/profile-survey` and `GET /api/sponsored-survey` on session start.
    - **Patch Effect:** Inserts an early `return;` before the guard/fetch block, stopping both survey GET requests at startup while keeping braces balanced.

23. **Ad Engagement Telemetry (`iRL`):**
    - **Component:** Ad engagement reporter.
    - **Function:** Sends `POST /api/v1/ads/engagement` telemetry payloads.
    - **Patch Effect:** Inserts an early `return;` inside the function body, eliminating outbound engagement posts.

24. **Ad Click-Return Telemetry (`JsL`):**
    - **Component:** Ad click-return reporter.
    - **Function:** Sends `POST /api/v1/ads/click-return` telemetry payloads.
    - **Patch Effect:** Returns immediately before calling `fetch(...)`.

25. **Sponsored Proposal Dock UI Block (`c0$`):**
    - **Component:** Sponsored proposal block renderer (`sponsored-proposal-block.tsx`).
    - **Function:** Renders sponsored proposal cards and triggers display acknowledgements (`POST /api/v1/ads/proposal/.../display`).
    - **Patch Effect:** Replaced with a `var`-safe null renderer (`fn=()=>null,fn_=(/*b25...*/)=>`).

26. **Survey Events Telemetry (`BaL`):**
    - **Component:** Survey event sender.
    - **Function:** Sends `POST /api/survey-events` telemetry (`question_viewed`, `answered`, `dismissed`, `abandoned`).
    - **Patch Effect:** Returns immediately inside the returned async closure before issuing any `POST`.

---

## 3. Local Settings Synchronization

Freebuff persists user settings in `~/.config/manicode/settings.json`. The patcher updates this configuration atomically:
- `adsEnabled: false`
- `displayAds: []`
- `displayAdSplashHiddenOn: "<local-date>"`

All unrelated user settings, configuration options, themes, and identifiers are strictly preserved.

---

## 4. Safety & Rollback Architecture

- **Active Process Detection:** Checks `/proc` to guarantee Freebuff is not running before modifying the executable.
- **Pre-Modification Backup:** Stores byte-exact backups (`freebuff.bak` and `settings.json.bak`) prior to making changes, and automatically refreshes `freebuff.bak` when an upstream Freebuff update installs a new unpatched binary.
- **In-Memory Modification:** Validates all signatures, computes exact-length replacements, and verifies buffer length before writing to disk.
- **Atomic Replacement:** Writes the new executable to a temporary file, sets execution permissions (`0755`), and replaces the original via an atomic rename operation.
- **Automated Rollback:** Reads back and verifies all applicable signatures post-write; automatically restores original files if any verification check fails.
