# mr-gui design rules and motion moments (proposal for Brian's rulings)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-17, at refugium-wallet `origin/main` 4baac7e8.
Brief: coordinator `briefs/author-mrgui-design-rules.md`. Status: PROPOSED. Brian rules every R row
(section C), every M moment (section F) and every G point (section G); sections A, B, D and E are
the rules every later GUI agent follows once Brian accepts them.

Scope: mr-gui's Slint UI (`crates/mr-gui/ui/`, Slint 1.18.1 per `Cargo.lock`). Documentation only:
no `.slint`, `.rs` or spec file changes here. Brian keeps the dark theme, the grid layout and the fonts.
Every `file:line` below is at 4baac7e8, relative to `crates/mr-gui/ui/` unless it names another path.

Sources, read as references only (nothing installed):
- [UI] `design/SPEC_ui_refugium_wallet.md` §5 (line 3829): theme.slint's source, approved by Brian 2026-10-04.
- [DS] Brian's Refugium design system snapshot (Oct 2026 web/React canvas): `README.md`, `tokens.json`.
- [Emil] github.com/emilkowalski/skills @64eb3deb (MIT): apple-design, emil-design-eng,
  animation-vocabulary, find-animation-opportunities, review-animations, animation-performance,
  remove-animations, learn-taste.
- [Imp] github.com/pbakaus/impeccable @d41d9860 (Apache-2.0): skill, polish, critique, animate.
- [Slint] https://releases.slint.dev/1.18.1/docs/slint/reference/language/animations/ and
  .../reference/common/ (transforms, opacity); compile and runtime probes listed in the agent report
  `coordinator/agent-reports/author-mrgui-design-rules.md` (throwaway crates, not committed).

Web-only advice dropped as not applicable to Slint, by name: CSS `@starting-style`, `will-change`,
compositor/main-thread placement, WAAPI and Motion-library notes, `transform-origin` from CSS
variables, gesture physics (drag, momentum, rubber-banding, velocity dismissal), hover media queries,
`backdrop-filter` materials, Impeccable `foundations` (web ops: 404 page, social previews).

## A. Principles

| # | Principle | Source |
|---|---|---|
| A1 | A vault: calm, exact, old, and as plain to read as a bank statement. | DS README "Refugium" |
| A2 | Colour carries one meaning each and never alone: a word or icon goes with every state. | DS "Three colour meanings"; UI §5.1 |
| A3 | Every motion has a named purpose (feedback, status, state change, preventing a jump, completion); "it looks nice" is not one. | Emil find-animation-opportunities "The Gate"; Imp animate |
| A4 | Feedback on press, at once: a control changes the moment it is pressed, not on release. | Emil apple-design §1 |
| A5 | Never block input during motion; a change mid-flight starts from where the value is now. | Emil apple-design §3 |
| A6 | The more often a holder sees it, the less it moves; keyboard actions do not animate. | Emil emil-design-eng "frequency"; remove-animations gate |
| A7 | What a holder reads, compares or copies never moves. | Emil remove-animations "functional data"; DS mono rule |
| A8 | Restraint first: a short list of moments that earn their place beats motion everywhere. | Emil find-animation-opportunities "Operating Posture" |
| A9 | The app must not look dead: work in progress shows it is alive (Brian 2026-11-17). | Brian's ruling, pre-brainstorm §1a |

## B. Tokens as shipped

### B1. `theme.slint` (global `Theme`)

| Token | Value | Usage (theme comment) | Cite |
|---|---|---|---|
| ground | #050B17 | Window background | theme.slint:16 |
| glow | #0F2A4D | Radial glow at the top | :17 |
| panel | #0B1628 | Cards and sections | :19 |
| panel-raised | #12284A | Selected card, current step | :21 |
| line | #16294A | Decorative dividers only | :23 |
| line-soft | #1C3354 | Decorative dividers only | :24 |
| control-edge | #5F80AE | Borders of inputs, toggles, empty cells (3:1) | :26 |
| text | #E8F3FF | Body text | :28 |
| text-muted | #B7CBE4 | Secondary text | :30 |
| caption | #8FA8C8 | Captions of 12 px or more on `panel` | :32 |
| frost | #CFE9FF | Primary buttons | :34 |
| on-frost | #05213F | Text on frost | :35 |
| ice | #7CC4FF | Accents, links, focus ring, "funded" | :37 |
| ice-light | #9DD3FF | Accents (lighter) | :38 |
| amber | #F2B35B | Only for things that need the user to act | :40 |
| heir | #C9B6F2 | Heir role tiles, sealed-card outline | :42 |
| network-text | #9FF0CF | Non-mainnet band text | :44 |
| network-ground | #0E3A31 | Non-mainnet band ground | :45 |
| glow-mid | #0B1F3C | Glow middle stop (mockup shade) | :48 |
| panel-deep | #081121 | Wells, status bar | :49 |
| card | #0D1A30 | Resting card inside a panel | :50 |
| nav-active | #102442 | Current nav item | :51 |
| nav-hover | #0B1A31 | Nav item hover | :52 |
| button-hover | #0E1E36 | Secondary button hover | :53 |
| frost-hover | #E2F2FF | Primary button hover | :54 |
| ice-deep | #3D8BFF | Dark end of the funded bar | :55 |
| empty-bar | #2A3E5E | Empty epoch bar | :56 |
| amber-pale | #FFD9A0 | Amber text, bar light end | :57 |
| amber-soft | #E9CFA8 | Text inside amber callouts | :58 |
| amber-ground | #1E1608 | Amber callout fill | :59 |
| amber-line | #6B4A1A | Amber callout border | :60 |
| on-amber | #2A1A04 | Text on amber | :61 |
| display | "Cinzel" (600, 700 bundled, :5-6) | Headings, every epoch numeral | :65 |
| body | "IBM Plex Sans" (400, 500, 600, :7-9) | Body | :67 |
| mono | "IBM Plex Mono" (400, 500, :10-11) | Amounts, heights, addresses, plate strings | :69 |
| body-size | 15px | Body | :71 |
| body-min | 14px | Minimum body | :72 |
| tag-min | 12px | Minimum tag | :73 |
| min-target | 44px | Target size (UI §5.5) | :76 |
| narrow-below | 960px | Narrow layout breakpoint | :78 |

There are no spacing, radius, shadow, scrim, motion or type-role tokens.

### B2. Values hard-coded in components that should be tokens (list only; not fixed here)

| Value | Where | Kind |
|---|---|---|
| #050B17E0 (ground at 88 %) | round/modal.slint:9 | modal scrim |
| ice at 22 % (#7CC4FF38), blur 28px | round/create.slint:674-675 | selection glow |
| plate tints #E3EEF8→#9FB3C8, #F3E2C6→#C9A46A, #D4E9F7→#7FA9C9 at 135° | round/create.slint:2095-2097 | plate faces |
| #1D2A3C | round/create.slint:2108, :2120 | text on a plate |
| glow geometry: centre 0.7 width, 1400x1000 px, stops 0/30/70 % | widgets.slint:270-278 | page glow |
| 34px page title (×3), 30px, 24px (×2), 20px (×4), 19px (×2), 16px (×2), 13px (×2), 12px (×7) font sizes | e.g. round/parts.slint:187, :209, :175; widgets.slint:252, :313; dashboard.slint:343, :497, :544 | type roles |
| letter-spacing 2px, 0.8px, 0.6px, 2.4px, 1.8px, 2.16px, 1.36px, 0.57px, 1.4px | widgets.slint:32, :39, :254, :314, :320; round/parts.slint:177, :189, :211; dashboard.slint:344 | tracking |
| line-height-factor 1.55/1.3 and 1.5/1.3 | round/parts.slint:202; round/create.slint:740 | leading |
| radii 3.5, 4, 5, 6, 8, 9, 10, 11, 12, 14, 16, 18 px, height/2 | e.g. widgets.slint:118, :241, :262; round/parts.slint:273; wizard/parts.slint:330; round/create.slint:618, :2094 | radii |
| spacing 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 28, 32 px (8px ×50, 12px ×46, 10px ×43) | every layout | spacing |
| disabled opacity 0.5 | widgets.slint:124; round/parts.slint:286; round/create.slint:596, :684, :910; wizard/parts.slint:176 | disabled state |
| icon 18px, stroke 1.8px | widgets.slint:50, :53 | iconography |
| column 720px | start.slint:28; round/modal.slint:39-40 | layout |
| status bar min height 52px | shell.slint:168 | layout |

## C. Reconciliation with the design-system snapshot (Brian rules each row)

"Keep" = keep theme.slint's value; "DS" = adopt the snapshot's. Contrast ratios are WCAG 2.x,
computed (agent report). Where UI §5 already ruled, the row says so: changing it reopens that ruling.

| # | Item | theme.slint (cite) | DS | What the holder sees if chosen | Recommendation |
|---|---|---|---|---|---|
| R1 | Token names | `panel`, `text`, `frost`, `ice`, `caption`... (theme.slint:16-61) | `surface-200`, `ink`, `ice-100`, `ice-300`, `ink-muted`... | Nothing either way (code names only) | Keep names; add a DS-name column in this file's B1 when DS work resumes |
| R2 | Control border | control-edge #5F80AE, 4.47:1 on panel (:26; UI §5.1 ruling B2-M1) | line-control #2A4A75, claims 3:1, measures 2.01:1 | DS: input and toggle borders fainter, below the 3:1 control floor | Keep |
| R3 | Caption under figures | caption #8FA8C8 (:32) for every caption | ink-caption #9FB6D3 (8.71:1) beside ink-muted #8FA8C8 | DS: captions under figures one step lighter | Keep (one caption colour) |
| R4 | Completed step disc | Disc: transparent with `ice` border (wizard/parts.slint:219-225) | surface-done #16335A fill | DS: done steps get a filled disc | DS (adds one token) |
| R5 | Hover shades | nav-hover, button-hover, frost-hover (:52-54) | none defined | DS: no hover change | Keep |
| R6 | Page glow | glow → glow-mid (30 %) → ground (70 %), centre 0.7 width (widgets.slint:270-278) | ground-glow fading to ground by about 60 %, top centre (dashboard 70 % across) | DS: a slightly smaller glow | Keep |
| R7 | Selection glow | ShapeCard only: 28px, ice 22 % (round/create.slint:674-675); PresetCard and EpochColumn none (wizard/parts.slint:427-430, dashboard.slint:292-294) | glow-selected 24px, ice 25 %, on every selected epoch or preset card | DS: every selected card glows, a little tighter and brighter | DS values, applied to every selectable card |
| R8 | Funded bar | ice-light → ice-deep (dashboard.slint:359) | ice-100 (= frost #CFE9FF) → ice-500 | DS: bars start lighter at the top | DS |
| R9 | Plate faces and chips | three tints hard-coded, text #1D2A3C (round/create.slint:2095-2120; UI §5.3 "three tints") | brass gradient for plate faces, plate-ink #2A2010, chip-mr1/ms1/mk1 flat chips with surface-200 text | DS: one brass face; kind shown by a chip | Keep (UI §5.3), as tokens |
| R10 | Heir and network colours | heir #C9B6F2, network #9FF0CF on #0E3A31 (:42-45; UI §5.1 *default*) | absent (three meanings only) | DS: no heir tint, no non-mainnet band colour | Keep |
| R11 | Modal scrim | #050B17E0 (round/modal.slint:9) | none | Nothing (DS silent) | Keep, as a token |
| R12 | Body size | 15px (:71; UI §5.2 D24-E19) | body 14px, line height 1.5 | DS: all body text 1 px smaller | Keep |
| R13 | Labels and hints | 14px (:72; UI §5.2) | small 13px | DS: below UI §5.2's 14 px minimum | Keep |
| R14 | Tags and tagline | tag-min 12px (:73); Brand tagline 12px, 1.8px (widgets.slint:319-320) | tag 11px/600/0.06em; tagline 11px/0.16em | DS: below the 12 px minimum | Keep |
| R15 | Page intro (lead) | 15px ×1.55 (round/parts.slint:198-202); stand-in wizard 16px (wizard/create.slint:149) | lead 16px/1.55, at most 640px | DS: intros 1 px larger and narrower | Keep 15 (UI §5.2); align the stand-in wizard later |
| R16 | Section and card title | 19px, 0.03em (round/parts.slint:209-211); dashboard 20px (dashboard.slint:544) | section-title 22px/0.04em; card-title 18px/0.04em | DS: two heading sizes instead of one | Keep (UI §5.2 one role) |
| R17 | Heading tracking | Heading 0.8px at any size (widgets.slint:39) | 0.04em on every title | DS: 34px headings tracked 1.36px | DS (0.04em, as PageTitle already does at round/parts.slint:189) |
| R18 | Kicker tracking and colour | Kicker 2px (0.167em), text-muted (widgets.slint:31-33); StepKicker 2.16px, caption (round/parts.slint:175-178) | eyebrow 12px, 0.18em, ink-muted (= caption) | DS: the stand-in kicker matches the round one | DS (= StepKicker) |
| R19 | Figure sizes | round screens: amounts 15px mono (round/balance.slint:198); stand-in dashboard 24px/500 (dashboard.slint:497) | balance-hero 30px, balance 26px, amount 14px | DS: large balances on the round Balance screen | Keep round (UI §5.2 Value role); open for a Balance redesign (G9) |
| R20 | Cinzel 500 | not bundled (theme.slint:5-6) | loaded (500, 600, 700); no DS style uses it | Nothing | Keep |
| R21 | Line height | Slint `line-height-factor` set at two sites only (B2) | a line height per style | DS: steadier leading on every role | DS, through type-role tokens (UI §5.2 already converts CSS factors) |
| R22 | Spacing scale | 14 literal steps (B2), no tokens | space-1..9 = 4, 8, 10, 12, 16, 22, 26, 28, 48 | DS: 2, 6, 14, 18, 20, 24, 32 px gaps move to neighbours | DS scale as tokens for new work; existing gaps change only screen by screen |
| R23 | Radii | 9px pills (round/parts.slint:273, wizard/parts.slint:168), 8px band (widgets.slint:241), 11-12px tags (wizard/parts.slint:330, dashboard.slint:236), 6px plate (round/create.slint:2094), 5px tick box (round/create.slint:618) | radius-md 10 for anything clickable and plate faces; pill 999 for tags | DS: pills 1 px rounder, tags fully round, plates rounder | DS for new work; G8 for existing |
| R24 | Plate relief shadow | none (plate tiles flat) | plate-relief (inset highlight + 10/30px drop) | DS: plates lift off the panel | Keep flat (Slint 1.18.1 Rectangle docs list drop-shadow properties only, no inset shadow; the 1px highlight would be a drawn line) |
| R25 | Focus ring | 2px ice at 2px offset, plus 2px ground ring inside on frost buttons (widgets.slint:9-26; UI §5.1) | 2px line-focus at 2px offset | DS: no inner ring on primary buttons | Keep |
| R26 | Past or opened items | full opacity | 0.7-0.8 opacity | DS: past epochs and done items fade back | Brian (G10) |
| R27 | Checklist glyphs | Path check icon (wizard/parts.slint:87) | text glyphs ✓ ○ ◈ ◇ | DS: text marks in checklists | Keep (glyph coverage in Plex not checked) |
| R28 | Column widths | 720px start and dialogs (start.slint:28, round/modal.slint:39) | main column up to 1200px, gutters 16-48px | DS: wider pages on large windows | Keep for round screens |

## D. Rules

| Topic | Rule | Tokens |
|---|---|---|
| Colour meanings | Ice = act, safe, verified, focus; amber = the holder must act, time runs; heir violet = a heir role, never an action; network green = the non-mainnet band only; plate tints = steel only. Never mix; every state also has a word or icon (UI §5.1). | frost, ice, ice-light, amber*, heir, network-*, plate tints (R9) |
| Text colour | Body `text`; secondary `text-muted`; captions `caption` at 12px or more on `panel` only; nothing dimmer (7.42:1 is the floor). | text, text-muted, caption |
| Type roles | Use UI §5.2's role table (D24-E19); a new size needs a role there first. Values and verbatim mr text in Plex Mono, never labels, names, states or prose. Headings in Cinzel with 0.04em tracking (R17), kickers 0.18em. | display, body, mono, body-size, body-min, tag-min |
| Spacing | New work uses the scale in R22 once ruled; until then reuse a gap already used on the same screen. | (R22) |
| Radii | Clickable controls 10px; cards 16px; feature panels 18px; tags and dots fully round (R23 once ruled). | (R23) |
| Targets | Every control at least 44px high and wide. | min-target |
| Hover | Background shade only, no movement, no size change: frost → frost-hover, transparent → button-hover or nav-hover. | frost-hover, button-hover, nav-hover |
| Pressed | Every pressable control shows a pressed shade while `TouchArea.pressed` (today none does: no `.pressed` read in ui/). The shade is G2. | (G2) |
| Focus | 2px `ice` ring 2px outside; on a frost button also a 2px `ground` ring inside; present only while the control has keyboard focus; never animated. | ice, ground |
| Disabled | Drawn dimmed, takes no press, mouse cursor `not-allowed`, its reason as the accessible description. Today two looks exist (0.5 opacity at six sites, B2; WizButton outline only, wizard/parts.slint:108-112) and IceButton shows the `default` cursor (widgets.slint:147): G3, G4. | control-edge |
| Selection | Selected card: `panel-raised` fill, 1px `ice` border, selection glow (R7); resting selectable card: `control-edge` border. | panel-raised, ice, control-edge |
| Feedback: status | Ongoing work shows a live indicator next to its line (M3, M5) and its text; the text stays still. | ice |
| Feedback: completion | A done step or result shows the check icon in `ice` and its line; one completion moment at most per flow (M11). | ice |
| Feedback: warning | Amber notice (`amber-ground` fill, `amber-line` border, `amber-soft` text) with an icon; only for something the holder must do. | amber-* |
| Feedback: error | A refusal names what failed and what to do, in the notice role (UI §5.5: selectable). Colour does not carry it alone. | text, amber-* |
| Iconography | 24x24 path grid drawn at 18px, stroke 1.8px, round caps, `stroke` from the text colour of its control; literal shapes; no emoji; decorative (the control carries the name). | Icon (widgets.slint:45) |
| Layout grid | Sidebar, routed content and status bar (shell.slint:1); narrow below 960px stacks the sidebar above; round pages and dialogs at most 720px wide. | narrow-below |
| Light/dark | Dark only. | ground |

## E. Motion rules for Slint 1.18.1

Facts used (Slint docs cited above; probe results in the agent report):
- `animate` works on `int`, `float`, `length`, `physical-length`, `color`, `brush`, `angle` only (docs;
  probe: `bool` and `string` are compile errors). Fields: `delay`, `duration`, `easing`,
  `iteration-count` (negative = forever), `direction`, `enabled` (false = jump to the target).
- Easing default is `linear`; named curves include `ease-out`, `ease-out-quint`, `ease-out-expo`,
  `ease-in-out-sine`; `cubic-bezier(a,b,c,d)`; `spring(bounce)` with bounce -1..1 (probe: all compile).
- A global may hold `<duration>`, `<easing>` and `<bool>` properties that feed `animate` (probe
  t-tokens: OK); a global may not contain an `animate` block (docs).
- A property cannot have both an `animate` block and a state transition (probe: "cannot have
  transition because it already has an animation"): use one mechanism per property.
- Retarget: a new target mid-flight starts from the current value and runs the full duration again
  (runtime probe: reversal at 0.5 reached 0.75 after 100 of 200ms, linear); no jump, no velocity carry
  except for `spring` (docs).
- An element made by `if` animates in only if its init reads the start value before setting the
  target (runtime probe C: 0.75 seen). When its clock starts relative to creation: UNVERIFIED. Exit
  animation of an `if` element: UNVERIFIED; every rule here assumes it vanishes at once.
- Transforms (`transform-scale`, `transform-rotation`) "are not available for the software
  renderer" (docs, common properties), and mr-gui falls back to the software renderer
  (`crates/mr-gui/src/launcher.rs:116-118`). Layer opacity also differs there (docs).
- No backdrop blur (`backdrop-blur`, `blur`: unknown properties, probe). No OS reduced-motion query:
  the `Platform` global offers only os, style-name, decimal-separator, uses-mock-data, open-url,
  macos-bring-all-windows-to-front (i-slint-compiler 1.18.1 `passes/lower_platform.rs`; probe:
  `Platform.reduced-motion` is a compile error).

Rules:

| # | Rule |
|---|---|
| E1 | Animate only colour, brush, opacity and `drop-shadow-*`. No movement of laid-out content (x, y, width, height of a layout child), and no `transform-*` that carries meaning: under the software renderer it is lost. A transform may only add to a colour change that already carries the meaning. |
| E2 | Durations (proposed motion tokens, global `Motion`, names G6): press 90ms; hover and colour 120ms; state change 180ms; enter 220ms; exit 150ms; modal enter 220ms; completion and first-launch arrival up to 400ms; working pulse 900ms per direction; changed-value highlight 600ms (M9 only). Nothing else over 300ms. [Emil budgets 100-160 / 125-200 / 200-500ms; Imp 100-150 / 150-300 / 300-500ms] |
| E3 | Easing: `cubic-bezier(0.23, 1, 0.32, 1)` (strong ease-out, Emil) for enters, presses and state changes; `ease-out` for hover and colour; `ease-in-out-sine` for the working pulse only. Never `linear` (Slint's default: always set `easing`), never `ease-in`, no bounce or elastic, `spring` only with bounce 0. |
| E4 | Exit faster than enter (150 vs 220ms); press fast (90ms), release slower (150ms) by state `in`/`out` transitions. [Imp animate; Emil review-animations standard 9] |
| E5 | Interruption: never disable a control or swallow input while it animates; rely on Slint's retarget-from-current (E facts). |
| E6 | Frequency: keyboard-driven changes (focus ring, Tab, Enter, Esc) never animate; routine navigation gets colour only; occasional moments may enter; rare moments (first launch, mint) are the only delight budget. |
| E7 | Never move: amounts, heights, addresses, set ids, digests, card strings, seed or key words, plate strings, any number a holder compares or copies, and any secret field or secret display. No count-up, no fade of the value itself on update; a changed value may at most get a short highlight behind it (M9, Brian rules). |
| E8 | Text a holder reads never pulses or loops; a loop lives on a separate small indicator and runs only while the work runs; nothing loops at rest. Avoid cycles near 0.2 Hz [Emil apple-design §14]. |
| E9 | Reduced motion: one switch, `Motion.enabled` (G6, G7). Off: every `animate` with `enabled: Motion.enabled` jumps to its end state; loops stop and show their resting state; colour feedback (press, hover, selection) stays at 90-120ms because it carries meaning without movement [Emil, Apple: "fewer and gentler, not zero"]. |
| E10 | No moment may change what a holder can do or read at its end state: with motion off the screen is identical to today's apart from the pressed shade. Tests read end states with `Motion.enabled` false or after mock time. |
| E11 | A moment ships only with its M number ruled yes by Brian, its tokens from E2/E3, and a mock-time test of its end state. |

## F. Motion moments (Brian rules each yes or no)

Today mr-gui has no `animate`, `states`, `Timer` or `animation-tick` in `ui/` (grep): every change is
instant, which is the "dead app" feel. Effort: S = one property on a shared widget; M = a shared pattern
or several sites; L = a new drawing. RM = reduced-motion fallback (E9). All values are E2/E3 tokens.

### F1. Every screen (shared widgets)

| # | Trigger | Element | Property | Duration, easing | Purpose for the holder | RM | Effort |
|---|---|---|---|---|---|---|---|
| M1 | Press and release a button | IceButton widgets.slint:119; WizButton wizard/parts.slint:108; DashButton dashboard.slint:163; QuietButton round/create.slint:904 | background to the pressed shade (G2) | in 90ms, out 150ms; strong ease-out | Feedback: the app heard the press at once (A4) | same (colour) | S |
| M2 | Pointer enters or leaves a control | the hover sites: widgets.slint:120-121, :186; wizard/parts.slint:110-111, :169, :286; round/parts.slint:275; round/create.slint:904; dashboard.slint:164-165, :423 | background | 120ms ease-out | Prevents a hard flicker as the pointer sweeps; the app feels finished | same | S |
| M3 | A node job runs (`NodeBridge.job-running`) | status-bar Dot shell.slint:183 (Dot widgets.slint:90) | opacity 1 ↔ 0.45, `iteration-count: -1`, alternate | 900ms per direction, ease-in-out-sine | Status: Connect or Refresh is working, the app is not frozen (A9) | static dot | S |
| M4 | A notice, refusal or job line appears | ActionNotice widgets.slint:65; shell.slint:236 job line; Start T8 refusal start.slint:47 | opacity 0 → 1 (init reads, then sets) | enter 220ms strong ease-out; exit instant | Prevents a jump; draws the eye to new text that asks for action | instant | M |
| M5 | mr runs a command (`RoundBridge.mr-running > 0`) | MrWorking round/parts.slint:436 (every round screen): a new small ice dot beside the working text | opacity loop as M3 | as M3 | Status: mr is working; the text stays still (E8) | static dot | S |

### F2. Start screen

| # | Trigger | Element | Property | Duration, easing | Purpose | RM | Effort |
|---|---|---|---|---|---|---|---|
| M6 | First show after launch, once | Brand and the four buttons, start.slint:30-56 | opacity 0 → 1, 40ms stagger, one group | 220ms each, 300ms total, strong ease-out | Arrival: the vault opens calmly instead of popping in (rare: delight budget) | instant | M |
| M7 | First show after launch, once | page glow IceGround widgets.slint:274-278 | glow rectangle opacity 0 → 1 | 400ms ease-out | Arrival, with M6; nothing moves afterwards (no drifting glow) | instant | S |

### F3. Node screen

| # | Trigger | Element | Property | Duration, easing | Purpose | RM | Effort |
|---|---|---|---|---|---|---|---|
| M8 | "Show details" or "Hide details" | ShowDetails round/node.slint:208; DetailsButton round/parts.slint:562 | revealed part opacity 0 → 1 | 180ms strong ease-out; hide instant | State change: shows what the press opened | instant | M |

### F4. Balance, Receive, Send

| # | Trigger | Element | Property | Duration, easing | Purpose | RM | Effort |
|---|---|---|---|---|---|---|---|
| M9 | Refresh brings a changed amount | the row behind the amount, round/balance.slint:198 | a background highlight `panel-raised` → transparent; the amount text never moves (E7) | 600ms ease-out, once | State change: which figure changed (Brian: allowed or not?) | none | M |

### F5. Create (round) and Restore

| # | Trigger | Element | Property | Duration, easing | Purpose | RM | Effort |
|---|---|---|---|---|---|---|---|
| M10 | A shape card is picked | ShapeCard round/create.slint:668-675 | background, border-color, drop-shadow-blur, drop-shadow-color | 180ms strong ease-out | State change: which shape is chosen | colour only, no glow growth | S |
| M11 | Mint completes | MintedSection round/create.slint:1920-1929: check icon and "Refugium minted" title | opacity 0 → 1 (icon first, title 60ms later) | 400ms strong ease-out | Completion: the one big moment of the flow (rare: delight budget) | instant | M |
| M12 | A tick box is ticked | TickBox box round/create.slint:614-621 | background transparent ↔ ice; check mark opacity | 120ms ease-out | Feedback on the tick | same | S |
| M13 | A pill is chosen | Pill round/parts.slint:273-276 | background | 120ms ease-out | State change of a choice | same | S |
| M14 | The step changes (Continue, Back, rail) | RailStep wizard/parts.slint:285-286 (used by CreateRail round/create.slint:2346 and RestoreRail round/restore.slint:378); the step page round/create.slint:2534-2543 | rail background; page opacity 0 → 1 | rail 180ms; page 220ms strong ease-out | Spatial continuity: where in the seven steps the holder is | rail colour only; page instant | M |
| M15 | Restore's watch wallet is ready | Step6 state name round/restore.slint:317 | opacity 0 → 1 | 220ms strong ease-out | Completion of Restore | instant | S |

### F6. Save and Open dialogs (Modal)

| # | Trigger | Element | Property | Duration, easing | Purpose | RM | Effort |
|---|---|---|---|---|---|---|---|
| M16 | A dialog opens by a pointer press | Modal scrim round/modal.slint:9 and dialog box :38-44 | scrim colour alpha 0 → E0; box opacity 0 → 1 | 220ms strong ease-out; close instant | Spatial: a modal task sits above the screen (Apple scrim rule); not for Esc or keyboard opens (E6) | instant | M |

### F7. Stand-in dashboard and wizard (fixture data, CLAUDE.md "Fixtures versus real rounds")

| # | Trigger | Element | Property | Duration, easing | Purpose | RM | Effort |
|---|---|---|---|---|---|---|---|
| M17 | An epoch or preset card is selected | EpochColumn dashboard.slint:292-294; PresetCard wizard/parts.slint:428-430 | background, border-color | 180ms strong ease-out | State change (same recipe as M10) | colour only | S |
| M18 | Dashboard first show | epoch bars dashboard.slint:354 | bar height 3px → value | 400ms | Recommended NO: bars are figures the holder compares (E7) | none | M |

### F8. Rejected candidates (no animation)

| Where | Why rejected |
|---|---|
| FocusRing appearance (widgets.slint:9, :169) | Keyboard-driven (E6) |
| Sidebar route change, Content `if` per route (shell.slint:115-145) | Routine navigation (E6); colour only via M2 |
| Receive address, amounts, card strings, Sitting window secret fields (sitting.slint) | Never move (E7) |
| Moving or drifting page glow | Full-window moving background, slow oscillation [Emil apple-design §14] |
| Press scale (0.97) | Lost under the software renderer (E1); M1 carries the feedback |

### F9. Recommended first batch (8)

M1, M2, M3, M5, M4, M6, M10, M16: press and hover answer every pointer action, the two working
indicators show the app is alive while it works, new notices arrive instead of popping, the start
screen arrives once, and the two most-seen state changes (card pick, dialog) gain a bridge.

## G. Open points for Brian

1. Accept sections A, B, D and E as the binding rules for mr-gui GUI work?
2. Pressed shades (M1, D "Pressed"): frost button → ice-light #9DD3FF (on-frost 10.18:1); secondary → nav-active #102442 (text 13.82:1); amber → amber-pale #FFD9A0 (on-amber 12.57:1)? Recommendation: these reuse existing tokens.
3. One disabled look: 0.5 opacity everywhere, or WizButton's outline-only (wizard/parts.slint:108-112)?
4. IceButton's disabled cursor: `default` today (widgets.slint:147); the rule says `not-allowed`: change it?
5. Each R row R1-R28 (section C): keep or DS.
6. Motion token global name and fields (proposed `Motion`, with `enabled`, durations and curves of E2/E3).
7. Reduced motion has no OS query in Slint 1.18.1: an app setting, an environment variable, reading each OS's setting from Rust (new code per OS, unverified), or no switch for now?
8. Existing radii and gaps off the DS scale (R22, R23): change screen by screen as each is touched, or leave?
9. Larger balance figures on the round Balance screen (R19): a separate spec delta, or never?
10. Past or opened items at reduced opacity (R26): yes or no?
11. Each motion moment M1-M18: yes or no; and the first batch in F9.
12. M5 adds a small dot beside mr's working text and M3 reuses the status dot: no new words, but a new picture; accept?
13. The status-bar Dot is always `ice` whatever the node state (widgets.slint:91, shell.slint:183): colour it per state (would need a state-to-colour rule)?
