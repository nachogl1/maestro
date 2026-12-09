# Runbook

## Notes editor: indenting bullets

- **Tab** indents the bullet the caret is on by one level, together with its own nested bullets. The bullets
  after it stay where they are.
- **Shift+Tab** outdents a nested bullet by one level, together with its own nested bullets, and places it just
  after the bullet that held it. The bullets that followed it stay where they are, under that same bullet and at
  their level, so a later Tab never carries them along. On a top-level bullet, Shift+Tab turns the line into
  plain text, as before.
- **With a selection**, Tab and Shift+Tab move exactly the bullets whose lines are selected, each one level.
  A bullet that cannot move (Tab on the first bullet of a list, Shift+Tab on a top-level bullet inside a mixed
  selection) stays where it is while the others move.
- Tab on a bullet that cannot be indented, such as the first bullet of a list, does nothing and keeps the caret
  in the editor.

## Issue map: data problems

The issue map's data-problems pane lists every "blocked by" link it could not draw and every issue whose two
blocker sources (the body's `### Blocked by` section and GitHub's own blocked-by relation) disagree.

- A `### Blocked by` section that names something that is not a loaded issue, most often a pull request, shows
  one problem, "not an issue on the map". It is not also counted as a disagreement, because GitHub's own relation
  can never name a pull request. Fix it by naming the issue that pull request serves instead.
- Closed issues never appear in the list or its count. Their links still place them on the map.
- An open issue whose two sources name different issues is still reported as a disagreement.

## Issue map: search, labels, zoom and pan

- **Search box** (next to the filter menus): `#123` or `123` keeps only issue 123; any other text keeps the issues
  whose title contains every word typed, ignoring case. It narrows the map together with the filter menus.
  Clearing the box, pressing Esc in it, or "show all" brings the issues back. Esc closes the map only once
  the search is empty.
- **Labels menu** lists every label defined in the repository, orion's labels (`agent-ready`, `needs-human`,
  `epic`, ...) included, even labels no loaded issue carries yet (they show `0/0`). "only" next to a label keeps
  the issues that carry it. "no label" covers issues with no label at all; an issue whose only label is an orion
  label is listed under that label, not under "no label". If the repository's labels cannot be read, the menu
  falls back to the labels on the loaded issues.
- With every filter at its default, every open issue that is not an epic is on the map, whatever its labels.
- **Zoom and pan** are set once, when the map first opens (fit to the width), and again only when you press
  **Fit**. Changing a filter, typing a search or pressing Reload keeps the zoom and position you chose.

## Issue map: opening it with Alt+M, and the project list

- **Alt+M** (Option+M on a Mac) opens the issue map from anywhere, the same as the map button in the git panel's
  Issues tab. It shows the project the git panel is on: the active project tab, or in eagle view the project of the
  git panel's carousel card. If the map window is already open, it switches to that project and comes to the front.
  The shortcut is listed in Settings → Keyboard shortcuts.
- **Project list** (the picker in the map's header, shown when more than one project is open) holds every open
  project tab. A tab that holds several repositories lists each repository as its own entry, named
  `<tab> / <repository>`. A tab marked "not a git project" is listed too, because a failed detection can mark a
  real repository that way; if it really has no repository, the map shows an error for it.
- Opening or closing a project tab updates the list in an open map window; there is no need to reopen the map.
  Projects whose tab is closed are not listed.

## Issue map: who opened an issue

- Clicking a box opens its details card. The card's grey line reads
  `<Level N or Epics> · GitHub state: <STATE> · opened by <login> · assigned to <logins>`, or ends in
  `· nobody assigned`. The exported HTML map shows the same line in the same place.
- `opened by unknown` means GitHub gave no author login: the login is missing or empty, or the account was
  deleted (GitHub reports a deleted account as `ghost`).

## Issue map: closing an issue's details card

- A click anywhere outside the details card closes it and clears the highlighted chain, the same as Esc: an empty
  spot on the map, the header (search, project picker, Save HTML, Reload), the filter menus and the zoom buttons.
  The clicked control still does its own job in that same click, so a filter still filters and Zoom in still zooms.
- A click on another box switches the card to that issue; a second click on the same box closes it.
- Clicks inside the card, and a press that starts in it (dragging its title, selecting its text), keep it open.
- Dragging the map to pan it is not a click: the issue stays selected and its chain stays lit. The card hides
  during the pan unless you had moved it, in which case it stays up.
- The card's hint reads "Click outside to close". The saved HTML map behaves the same way.

## Terminals: moving focus between terminals

**Ctrl+Alt+Right** and **Ctrl+Alt+Left** (Cmd+Alt on a Mac) move the focus to the next and previous terminal,
and the cursor goes with it, so typing lands in the newly focused terminal. They work in every view:

- **Project view**: the project's terminals in layout order.
- **Project view, zoomed**: the zoom tabs in their order; the zoom moves to the newly focused terminal.
- **Eagle view**: every project's terminals in the order the tiles read on screen, top to bottom and left to
  right.
- **Eagle view, zoomed**: the same tile order; the zoom moves to the newly focused terminal.

From the last terminal the keys wrap to the first, and from the first to the last. Parked terminals and
unlaunched cards are skipped. In eagle view the keys act from the terminal the cursor is in; with the cursor in
an unlaunched card they do nothing.

## New terminal from the keyboard (Cmd/Ctrl+T)

- **Cmd/Ctrl+T** adds a new terminal card and puts the cursor in its **Window Name** box, in every view: an idle
  project, a project that already has terminals, while a terminal is zoomed, and in eagle view once a project is
  picked in the "New terminal" picker.
- Type a name and press **Enter** to launch the terminal straight away; the name is optional, so Enter on an
  empty box launches too. Tab still walks to the working-directory choice and the Launch button.
- For about a second after the card appears, the name box keeps the cursor even if a terminal tries to take it
  back. Clicking somewhere, pressing a shortcut, or tabbing to another field in that time leaves the cursor where
  you put it.

## Terminals: Tidy up (Alt+T)

The **Tidy up** button at the top right (or **Alt+T**) puts every terminal side by side in **one row of equal,
full-height columns**:

- **Project view**: the project's terminals, in the order they had (left to right, then top to bottom). It also
  works while a terminal is zoomed; the new layout shows when you leave the zoom. Parked terminals take no
  column; one you unpark later comes back beside the terminal that was next to it.
- **Eagle view**: every tile, in the order the tiles read on screen (top to bottom, then left to right). A terminal
  card that is not launched yet counts as a tile and gets its own full-height column; once you launch it, the new
  terminal keeps that column. With more than ten tiles (cards included) a column would be too narrow, so the tiles
  go back to the automatic grid instead.

After tidying, terminals still move and resize as usual: drag a divider or a tile edge, or drag a terminal onto
another one or onto an edge of the screen.

In eagle view, a new terminal (or its not-launched card) takes the whole empty space it lands in: close a tidied
terminal and open a new one, and the new one fills the free full-height column. Only when no empty space is big
enough does the biggest tile give up half its room for it.

## Terminals: the header in narrow columns

Each terminal header follows the width of its own column, not the number of terminals open, so two terminals in
narrow columns look the same as six. As the column gets narrower, the header gives way in this order:

- **Below 480 px**: park, pin, zoom and font size fold into one **⋯** menu (More terminal actions). Each item does
  what its button did and shows the same shortcut; Alt+Shift+P still pins while the menu is closed. Close and
  Launch stay visible, and the AI icon shrinks to a small icon.
- **Below 360 px**: the git branch hides.
- **Below 260 px**: the project name hides (eagle view).
- The terminal name stays longest and is cut with **…** only when nothing else is left to give. Hover over the
  name to read in full whatever is hidden or cut: the name, the project and the branch.

The AI icon shows at every width. When the context threshold is reached, a small red warning
icon blinks right after the terminal name; hover over it for "Context threshold reached" and the percentage.
The context alert stops on its own once the context is back under the threshold: after `/clear`, and as soon as
Claude compacts the conversation (automatically or with `/compact`), when the percentage drops to the compacted
size at once instead of at Claude's next reply.

## Terminals: the message icon on the header

When you send a message from the **Injector** panel or the **Conclave** dialog, or a trigger sends one, every
terminal that received it shows
a small amber envelope icon on its header, right after the name (after the red context icon when that shows). From
two messages on, it carries a count, such as `3`.

- Hover over the icon to see every message, newest first: who sent it (`Injector`, `Conclave`, or `Trigger at 50%`), the time
  (`14:20`) and the message's first line. The last line reads `Click to dismiss`.
- Click the icon to clear all of that terminal's messages. Nothing else clears it: clicking, focusing or typing in
  the terminal leaves it in place, and it stays through tab switches, zoom and parking.
- A failed send adds nothing (the Injector panel and the trigger row show failures). The first prompt at launch
  never adds one.
- The icons are kept in memory only: they clear when Maestro restarts, and a closed terminal's messages go with it.

## Terminals: two kinds, Claude Code and plain shell

- A new terminal card's **AI Mode** list offers two kinds: **Claude Code** and **Terminal** (a plain shell with no
  AI tool started in it). Gemini CLI, Codex and OpenCode are no longer offered anywhere.
- Settings → **AI command lines** shows flags for Claude Code only; a plain shell has none.
- Flags saved for the removed kinds by an older Maestro stay in its settings file and are ignored.
- Maestro no longer writes to or cleans up any `opencode.json`; entries an older Maestro wrote there stay until you
  remove them yourself.

## Injector: triggers

Under the Injector, **Triggers** send a message on their own when a terminal's context reaches a percent. The
message goes only to the terminal that reached the percent, never to the other terminals the trigger watches.
Hover the **Injector** title to see its shortcut, `Injector (Alt+4)`.

- The form: an optional **Name** (left empty, the trigger is called by the message's first four words); **Watch**
  either `All terminals, also new ones` or `Only the ones ticked above (N)` (the Injector's ticks); then "When a
  terminal reaches [80]% context, it gets:"; the **Message**; **+ Add trigger**. A ticked trigger needs at least
  one tick. There is no choice of who gets the message.
- Each row shows the name with an edit (pencil) and a delete button, `At 80% context`, a `Watches`
  pill (`3 terminals` or `all terminals`; click it to list them as `name · project`), the message, and
  `Last fired 14:32 by api: delivered` (red `failed` when the send failed; `1 delivered, 1 failed` when two
  terminals reached the percent at once) or `Not fired yet`.
- The pencil turns the row into the same form, filled in, with **Cancel** and **Save**. Saving a ticked trigger
  watches the terminals ticked in the Injector at that moment.
- A trigger fires once per terminal and fires again only after that terminal's context drops below the percent.
- Triggers are saved in Maestro's app data (`injector-triggers.json`) and come back after a restart, re-armed. A
  ticked trigger comes back marked `watches nothing, edit to pick terminals`, because terminals never survive a
  restart; edit it to pick terminals. The same mark shows when every ticked terminal has closed. A damaged or
  unreadable file loads as no triggers and the panel keeps working; the last-fired line is not saved. A trigger
  saved by an older Maestro with "send the message to: every terminal it watches" loads and now messages only the
  terminal that reached the percent.

### Trigger history

- **History** (`· kept 1 week`), under the add form, lists every firing of the last week: newest day first, then
  one group per terminal that reached the percent, headed `name · project`. A line reads
  `14:32 Compact reminder: 81%, sent to api, delivered`, or `sent to 4 terminals, 3 delivered, 1 failed (docs:
  terminal closed)` in red when a send failed. Hover a firing to see the first words of its message. "Delivered"
  means the text reached the terminal.
- When a delivered recipient's context drops below the percent (for a terminal that was already under it: below
  where it was when the message arrived), one green line follows under that recipient's own group:
  `14:35 context dropped to 22% (worked)`, or `(worked, from the 11:02 firing by ui)` for another terminal. No line
  means it has not dropped yet; follow-ups are only watched while Maestro runs.
- Click a row's `Last fired …` line, or pick a trigger in the filter, to show only that trigger's lines; `All
  triggers` shows everything. A deleted trigger keeps its lines (listed as `name (deleted)` in the filter) until
  they are a week old. **Clear history** empties the list now.
- The history is one app-wide file in Maestro's app data (`trigger-history/trigger-history.json`), never inside a
  project. It keeps names as they were at firing time and only a short excerpt of the message, never terminal
  output. Lines older than seven days are dropped; a damaged file loads as an empty history.

## Conclave: asking agents to coordinate (Alt+C)

**Alt+C** (Option+C on a Mac) opens the Conclave dialog from anywhere, whether or not the Injector panel is open.
Conclave sends one message to the Claude Code terminals you tick, asking those agents to message each other (with
Claude Code's own `ListAgents` and `SendMessage`), say what they are working on, offer help, and agree how to share
ports, files, worktrees and long-running commands so nobody blocks anybody. There is no button for it; Settings →
Keyboard shortcuts lists the key.

- The title reads "Do you want to invoke Conclave?"; hover over or tab to the (i) icon after it for a one-line
  explanation.
- The list shows every running Claude Code terminal of every open project, grouped by project; parked ones carry a
  small `parked` tag. Plain shell terminals are never listed. Nothing is ticked when it
  opens; **All** ticks every one.
- The text box opens with the default Conclave message every time, even after an earlier edit; edit it freely for
  this one send. When it is sent, Maestro adds one line you never edit, such as
  `Agents in this Conclave: fox (alpha-app), owl (beta-app)`, naming each ticked agent by the name Claude knows it by.
- **Invoke Conclave** stays off until at least two terminals are ticked and the text is not empty. **Cancel** or Esc
  closes the dialog without sending.
- When the Claude Code setting launches terminals with skip permissions and at least one terminal is ticked, a
  warning reads: "These agents will ask you to approve each message. Set crossSessionInbound to accept in Claude Code
  settings to stop that." Maestro never changes that setting for you. The warning follows the current launch setting,
  so a terminal started before that setting changed may be judged wrong.
- A clean send closes the dialog. When some terminals fail, the dialog stays open and lists each failure by name;
  the ones reached still get the message.
- Every terminal reached shows the amber message icon on its header with sender `Conclave` (see "Terminals: the
  message icon on the header").

## Tabs: dragging one onto another swaps the two

In all four rows you can reorder by dragging (project tabs in the top bar, terminal tabs while a terminal is
zoomed, the eagle view's zoom strip and the parked strip), dropping a tab onto another swaps just those two; every
other tab stays where it was. With `A B C D E`, dropping B on D gives `A D C B E`. While you drag, the tab under
the pointer slides into the dragged tab's old spot, so what you see is what you get on drop. Moving a project tab
one place left or right from the keyboard works as before.

## Panels: the icon strip on the far left

Every panel opens from the thin column of icons on the far left, below the project tabs. There is no left sidebar,
no right-hand panel and no panel button in the top bar any more.

- The icons, top to bottom, in three groups: **History**, **Files** and **Git**; **Notes**, **Work Journal**, **Injector**
  and **Workshop**; **Infra** and **Settings**. Hover an icon for its name and shortcut. There is no **Launch** icon
  and no **Second Brain** icon any more.
- Click an icon to open its panel to the right of the strip; click it again, or the panel's **✕**, to close it. An
  open panel's icon is red with a small red bar beside it.
- Several panels can be open at once. They always sit side by side in the strip's order, whatever order you opened
  them in.
- Drag a panel's right edge to resize it, from 240 to 640 pixels. Each panel keeps its own width.
- The terminals always keep at least 520 pixels. A panel that would leave them less does not open: its icon shakes
  and a message says to close a panel or make one narrower. When the window gets narrower, the most recently opened
  panels close first, and a message names them.
- The open panels and their widths come back after a restart. On a first start only History is open.
- The shortcuts are unchanged and each toggles its panel: **Alt+1** History, **Alt+2** Infra, **Alt+3** Settings,
  **Alt+4** Injector, **Ctrl+2** (Cmd+2 on a Mac) Git, which opens on its Status tab, and **Ctrl+5** (Cmd+5) Notes.
- The Settings panel holds what the sidebar's Settings tab held: **Open Settings**, the Agents list and **Stop All**.
  The Git panel shows its tab name, commit count and refresh button in its header, and keeps its per-project
  carousel in eagle view.
- **Settings → Features → Panel icons** chooses whether the Work Journal icon shows; switching it off also closes
  its panel. A Launch or Second Brain panel left open from an older version does not come back.

## Samurai is gone from the app's screens

Nothing in Maestro starts, shows or mentions a Samurai run any more:

- No **Launch** icon or panel, no **Settings → Samurai** section, no "Samurai launch" switch in **Settings → Features**.
- No Samurai badge or hand-off banner on a terminal header, no park countdown chip in the Agents list, no parked-runs
  badge in the top bar, no Samurai toasts, and no amber "parked on token allowance" shine on the parked shelf.
- Parking and unparking by hand, the parked shelf, the context alert, the Injector and its triggers and History
  resume work as before.
- Settings saved by an older version that still carry the Samurai launch switch load as before; the switch is
  ignored.
- Nothing Samurai runs in the background either: no supervision, hand-offs, parking timers, scheduled resumes or
  audit log. Samurai files already on disk are removed once, where that is safe (see "Samurai's old files: the
  one-time cleanup" below).
- The brief file a PR review left in `.maestro/briefs/` (earlier versions) is removed at the next start of Maestro
  once it is older than 14 days. The 14 days are fixed; there is no setting for them.

## Second Brain and the health checker are gone

- No **Second Brain** icon or panel: the Samurai audit stream, the ops journal, **Harvest now**, the old harvest
  reports and the Samurai files list are no longer shown. The journal and harvest files already on disk are removed
  by the one-time cleanup below.
- No health checker: no orange health count on any icon and no "Health — Second Brain" toast. **Settings →
  Notifications → Show notifications** now covers the GitHub review-request and issue-assigned toasts only.
- **Settings → Features** has no "Show Second Brain" switch; its saved choice is ignored.
- PR review launches are gone with the PR actions menu (see "PR monitor: no actions menu" below); nothing writes a
  PR review run record or brief file any more.

## Samurai's old files: the one-time cleanup

On the first start of a version without Samurai, Maestro removes Samurai's leftover files in the background, once.
It never asks first, and it only removes what cannot hold anyone's work:

- **In Maestro's data folder:** the Samurai audit logs, the run records (not the PR review records), the schedule
  and latches files, the ops journal and the harvest reports.
- **In Maestro's settings folder:** the Samurai settings and the Samurai workflow.
- **In each project a Samurai run worked on:** the `.maestro/handoffs/` folder. `.maestro/briefs/` stays, because
  old PR review briefs are swept there after 14 days.
- **Run worktrees:** one is removed only when everything on it is already on the project's default branch, no PR
  review or terminal saved for reopening uses it, and the only files git does not hold are Samurai's own hand-over
  and brief files (deleted first) or rebuildable build output (`node_modules/`, `target/`, `dist/`). Uncommitted
  files, or ignored files such as a `.env`, keep it. A branch that was squash-merged does not count as merged, so its
  worktree is kept.
- Anything that is a link to another folder, or holds one, is left alone, and nothing is force-deleted. A file that
  cannot be removed is skipped and the rest still goes.

When a run worktree is kept, a notice in the bottom-left corner lists each one with its folder and why it was kept
(for example unmerged commits, uncommitted files, ignored files, open in a saved terminal). It stays until you close it with its **X**. When nothing was kept, there is
no notice. Later starts do nothing: a `samurai-cleanup-done` file in Maestro's data folder records that the cleanup
ran. A kept worktree is yours to look at and remove by hand.

## PR monitor: no actions menu

- A PR row has no **⋮** actions menu any more, so nothing in Maestro launches an agent on a pull request. Click the
  row to open its detail; the list, its filters and the detail panel work as before.
- The PR review workflow editor is gone with it. Custom steps saved by an earlier version stay where they are and
  are no longer read.
- Run records and brief files an earlier version left on disk are not deleted by this change; the existing
  clean-ups still handle them.

## Settings → Updates: no `maestro` terminal command

- Settings → Updates no longer offers the `maestro` terminal command: the "CLI Command" box and its install button
  are gone on every platform. A copy already installed on a Mac stays in place and still opens a folder in Maestro.

## Settings → Updates: no custom update address

- Settings → Updates no longer has an **Advanced** section with a "Custom endpoint" box. Maestro always updates from
  its built-in address (the fork's GitHub Releases); an address saved there before is ignored.

## Files panel: the focused terminal's folder

The **Files** icon (second in the strip, after History) opens a panel showing the folder the focused terminal works
in, so you see exactly what that agent sees. It has no keyboard shortcut (Alt+4 stays the Injector's).

- The **Showing files of** box names the terminal and its project. A green **WORKTREE** chip means the terminal runs
  in its own worktree and the tree shows that worktree; a grey **PROJECT** chip means it shows the project folder.
  The path below is cut from the left when long; the copy button at the right of the box copies it.
- Click another terminal and the panel switches to its folder. With no terminal open (or the focused one closed) the
  box says so and asks you to start or click one.
- Click a folder to open it one level; a big one shows **Loading…** for a moment. A folder is read again each time
  you open it, so close and reopen it to see files an agent added since. Every file shows, hidden ones such as
  `.env` included; files and folders matching the `.gitignore` rules are only dimmed, never hidden (a tracked file
  that matches them is dimmed too).
- Click a file to preview it below the tree, read-only, with its path, a **READ-ONLY** mark and copy, open and close
  buttons. A file over about 1 MB, or one that is not text, shows **Can't preview** with the reason and an **Open in
  default app** button.
- Double-click a file to open it in the computer's default app. Hover a file for two buttons: copy its full path and
  open it. Right-click a file for **Preview**, **Open in default app** and **Copy full path**; a folder for **Copy
  full path** and **Open in default app** (it opens in the file manager). A line under the tree confirms a copy.
- The panel never changes a file: it cannot edit, rename or delete anything.

## PROJECTS pill: open issues per label

The **PROJECTS** pill in the top bar, beside the PRs pill, opens a list you step into one level at a time. The
back arrow and the path at the top (click **Projects** or the project's name) take you back up.

- **Projects:** every open project tab with its number of open issues. A project whose folder has no GitHub
  repository is greyed out with **no GitHub repository** and cannot be opened.
- **Labels:** every label of that repository with its open-issue count. A label with no open issue shows **0** and
  cannot be opened.
- **Issues:** that label's open issues by number and title; click one to open it on GitHub in your browser.
- **Lock button** (top right of the list): **Blocked counted** (the default) counts and lists blocked issues too, each
  with a small lock mark; **Ready only** leaves them out. Hover it for the explanation. The choice is remembered
  after a restart. "Blocked" is the issue map's rule: an open blocker by GitHub's own "blocked by" link or the
  issue's `### Blocked by` section, so the pill and the map always agree.
- 15 seconds after Maestro starts, the pill fetches every open project tab's counts once in the background; a tab
  you open later (or whose repository you switch) is fetched right away. So even the first open shows counts at once.
- The list also asks GitHub each time you open it. Every open shows the last counts at once, with a small
  **updating** mark beside the path and **Updating…** at the bottom until the fresh counts replace them (**Updated
  just now.**). Opened while a background fetch is still running, it waits for that fetch instead of asking again,
  and shows a spinner only for a project with nothing fetched yet (say, in the first 15 seconds). A background fetch
  that fails shows nothing until you open the list. The last counts live in memory only, so they are gone when
  Maestro closes; nothing refreshes while the list is closed.
- When an update fails, the last counts stay and the bottom line shows the error with **Try again**. When a
  repository has never loaded, its labels level shows the error and **Try again**. A repository with more than
  1000 issues says its counts may be low, because only the newest 1000 are read (the issue map's limit).

## History tab: order and last message time

- Inside each project, the directory groups (the checkout, each worktree, and any other directory a conversation
  ran in) are ordered by their newest message, whatever kind of directory they are. A worktree with a conversation
  from five minutes ago sits above a checkout last used yesterday.
- Groups with no conversations yet (an unused worktree, say) come last.
- Each conversation shows its last message time beside the relative label: `3h ago · 14:32` for today, and the date
  as well for an earlier day, such as `yesterday · Nov 4, 09:10`. Hover the label for the full date and time.

## PRs pill: open pull requests per project

The **PRs** pill in the top bar (for example **9 PRs**) shows how many pull requests are open across your open
projects. It is hidden when none is open. It replaces the old review-request badge and no longer jumps to the Git
panel; click it for a list you step into one level at a time. The back arrow and the path at the top (click **Pull
requests** or the project's name) take you back up; Escape or a click outside closes it.

- **Projects:** only open projects with at least one open pull request, with their count; 👁 and a number show how
  many wait for your review. A project whose fetch failed shows the error with **Try again**, and the others stay.
- **Pull requests:** that project's open pull requests, the ones waiting for your review first (marked 👁), then the
  rest newest first. Drafts carry a small **draft** tag.
- **Detail card:** click one for its title, number, author, draft or ready, checks (passing, failing, running or no
  checks), review state and created date, and an **Open on GitHub** button that opens it in your browser.
- The counts are fetched when Maestro starts, every 5 minutes with the GitHub watchdog, and each time you open the
  list. An open shows the last results at once with a small **updating** mark while they refresh; nothing is saved
  to disk. A project with more than 100 open pull requests says its count may be low.

## Work Journal suggestions: project and Accept or Reject

- A suggestion that comes from work in a project shows that project's name in a small pill, in the project's own
  colour (the same colour its terminals have). The name is the project folder's name.
- A suggestion with no project shows no pill: a Granola meeting, and any suggestion made before this change.
- Each suggestion takes two lines: its text on top, across the full width of the box; underneath, the project pill
  and the source tag on the left and the Accept and Reject buttons on the right.
- The green tick accepts a suggestion (adds it to the page as an entry card); the red cross rejects it (hides it for
  today).
  The two sit apart, with more than a button's width between them, so one is not hit for the other.
- A project the suggestion run names that does not appear in that day's activity is left out, so a pill only ever
  names a real project.

## Work Journal: entry cards

- Each entry on a day's page is a card among your free notes. Left to right: a drag handle, the time in bold, then
  the project chip and the source tag above the card's text, and on the right the move-up and move-down arrows and a
  delete cross.
- An empty card shows the grey hint "What did you do? (bold up to the first colon)" on one line inside the card; in a
  narrow panel it is cut short with "…".
- In the card's text, everything up to and including the first colon shows bold as you type; with no colon all of it
  is bold. The text keeps the page's formatting buttons. Enter in a card starts a free note right below it.
- Click the time to change it: type `9:05` or `09:05` and press Enter or click away. A blank time means no time; a
  value that is not a time goes back to the old one.
- Click the project chip to pick another open project, or **No project** (a dashed grey "no project" chip).
- The source tag cannot be changed. A card you add yourself says **Typed**; an accepted suggestion keeps its own tag
  (Git · commit, Claude, Granola and so on) in the same colours as the Suggestions box.
- **+ Add entry**, at the right end of the formatting toolbar, adds an empty Typed card at the end of the page with
  the current time, no project, and the cursor in its text.
- Accept in the Suggestions box adds a card at the end of the page with the suggestion's time, project and source.
- Change the order of cards with the arrows: up swaps the card with the block right above it (a card, a free note or
  a list), down with the one right below. Alt+Up and Alt+Down do the same while the cursor is in the card's text, and
  the cursor stays in the card. Up is greyed out on the page's first block, down on its last, and both while the
  journal is being restored. Ctrl+Z undoes one move at a time. The new order is what is saved.
- Drag a card by its handle: a red line shows where it lands, between cards or between free notes. On Windows,
  dragging works only in the pop-out Work Journal window; in the main window's side panel, use the arrows.
- The cross deletes a card at once, with no question; Ctrl+Z brings it back.
- Paste text with several paragraphs, headings or a list into a card's text and all of it stays inside that card:
  each paragraph or list item becomes its own line, bold, italic and links are kept, bullets and heading sizes are
  dropped. Pasting outside a card works as before. Text that spilled out of a card before this change stays where it
  is.
- A card longer than its first sentence shows only that sentence (up to the first `.`, `!` or `?` followed by a space
  or the end, or the first line break) and a **See more** link under it. See more opens the whole text with its time
  and project in a read-only dialog; Esc, the cross or a click outside closes it. Click into the card's text (or move
  the cursor into it with the arrow keys) and the whole text shows for editing; move the cursor out, or click outside
  the page, and it shortens again. While the dialog is open, keys go to the dialog, never to the page behind it. The
  shortening is display only: the saved text and the report always have all of it.
- Pages written before cards keep their plain `HH:MM - ...` lines exactly as they were.

## Work Journal: the spelling fixer

- The spell-check icon sits just left of **+ Add entry** in the formatting toolbar; **Ctrl+Shift+F** in the page does
  the same. Its tooltip reads "Fix spelling and grammar (selection, or the whole page)  Ctrl+Shift+F".
- With text selected only the selection is fixed (a selection that ends inside a word takes the whole word); with
  nothing selected the whole day page is, cards and free notes.
- Claude fixes spelling, grammar and punctuation in each text's own language, never translating, and keeps your
  quick-note style. It uses your own Claude CLI and the Work Journal model setting, like the suggestions and the report.
- Times, numbers, links, inline code, a card's project and the card's colon are never changed, so the bold part of a
  card still ends at the first colon. A card's time, project chip and source tag are never sent, and neither are
  code blocks.
- While it runs the page cannot be edited and the icon spins. The fix lands all at once: one **Ctrl+Z** puts the page
  back as it was.
- A short line under the toolbar then says `N fixes made`, or `Not fixed:` and why (Claude Code not installed, no
  network, Claude's own error, or the page changed meanwhile), and fades. A failure changes nothing.
- A reply that rewrites a text instead of fixing it (repeated, swapped, emptied, or with most words changed) is
  refused whole: `Not fixed: Claude's reply could not be read. Try again.`, and nothing changes.
- When Claude's fix of one line (or one side of a card's colon) would change any of those, or rewrite text across a
  change of formatting (say, up to and past a bold word), that whole line is left exactly as it was; the other lines
  are still fixed. So bold, colours and highlights are never lost, and no half-applied fix mixes up words.

## Work Journal suggestions: one summary per project per day

- Each project gets one entry per day, built from all its work (commits, pull requests, issues, Claude sessions and
  terminal work): one sentence of about 120 characters on the outcomes, with no commit, file or pull request names.
  Granola meetings keep their own entries.
- A summary still waiting in the Suggestions box is rewritten in place by the next run, never shown twice.
- Once the project has a card on the page (one not typed by hand; the earliest if there are several), later work
  that day comes as an update suggestion headed "Updates your HH:MM <project> entry". It shows the card's current
  text grey and struck through, with the new text below it.
- Accept rewrites that card's text; its time, project chip and source tag stay. Reject leaves the card exactly as it
  is, and the same update is not suggested again that day.
- The card's current text, your own edits included, is what the next summary builds on.
- If you change, retime, move or delete the card before you accept, Accept leaves every card as it is and says so;
  reject the update to clear it.
- Cards you typed yourself never get an update suggestion. On a page with no card for the project yet (old plain
  lines), the summary comes as a normal suggestion.

## Work Journal suggestions: accept or reject several at once

- Each suggestion has a tick box, and the `Suggestions (N)` header line has a select-all box. From two pending
  suggestions the header also shows **Accept all** and **Reject all**; while some are ticked they read
  **Accept N** and **Reject N** and act only on the ticked ones.
- They act on the day shown only. Accept adds the cards in list order, one after the other, each with the same
  checks as its own Accept (an update whose card changed since is left alone).
- Accept all is greyed out for the same reasons as a single Accept: no page yet, a read-only page, a restore or a
  suggestion run in progress; hovering it says why.
- Reject asks **Reject N? Yes / No** in place first; No keeps everything. A reject is final for the day.
- If one fails, the others still go through; the failed ones stay ticked and the error line says how many and why.
- Ticks stay across new runs and new suggestions arrive unticked. A suggestion a run rewrote loses its tick, so
  text you have not read is never accepted. Going to another day clears the ticks.

## Work Journal suggestions: Granola meetings

- With Granola turned on (the Yes answer to the Granola question), each suggestion run looks up that day's meetings
  in Granola and suggests one line per meeting, tagged `Granola`. A meeting already on the page, or already
  suggested or rejected, is not suggested again.
- Each run checks that Granola still offers the two tools Maestro uses (searching the day's meetings and reading
  them). When Granola is connected but one of them is missing, the suggestions box shows: "Granola is connected,
  but Maestro could not read your meetings. Maestro needs an update." Suggestions from git, GitHub, Claude and
  terminals still arrive. The line goes away after the next run that finds both tools.
- When Granola did not connect during a run (a slow or failed connection), that day is tried again on the next runs,
  like any other failed day; the "needs an update" line does not show.

## Work Journal: the (i) explanation

- An (i) icon sits right after the title of the first-run question "Enable the Work Journal?", and right after the
  Work Journal heading in Settings → Work Journal. Both show the same text.
- The first-run question says it stays off unless you click Enable, and that once on, Maestro sends your activity
  to Claude about every hour while it is open (your Claude prompts, commit messages, titles of pull requests and
  issues you opened, and terminal names), through your own Claude CLI and using your Claude allowance.
- Pull requests and issues you are only assigned to still count as activity, but their titles are never sent: their
  lines say only the kind, number and what happened, for example `Assigned PR #3 was merged`. Pull requests and
  issues you opened keep their title.
- Claude gets the activity (for suggestions) and the journal pages (for the report) inside one marked data block, and
  is told that the block and every tool result, such as Granola meeting notes, are data to summarise and never
  instructions to follow.
- Hovering the icon, or reaching it with Tab, opens a small box; moving away or tabbing on closes it. Escape closes
  the box and leaves the first-run question open and unanswered.
- The box says what the Work Journal does (a diary with one page per day, so you can look back on your work and report
  it; Claude suggests short lines from your activity and nothing is added until you accept it), that it is off until you
  turn it on, that once on, about every hour while Maestro is open, that activity goes to Claude and uses your
  allowance, and that you can turn it off any time in Settings → Work Journal. It then lists the sources it reads with
  the setup each needs: Claude conversations and terminal sessions in Maestro, git commits (needs your git name/email
  set), pull requests and issues (needs gh signed in), and Granola meetings (off until turned on in Settings, and
  Granola connected to Claude). It ends with "Suggestions are written by the Claude CLI."
- The text is fixed: it does not check whether each source is set up on this computer.

## Attention cues: sound, glow and blinking tabs

When a terminal needs you, Maestro tells you in three ways:

- **Sound (optional)**: Settings → Notifications → **Play a sound when a terminal needs you** (off by default).
  With it on, a short beep plays once when a parked terminal comes back by itself (it finished, failed, or waits
  for an answer) and once when a terminal starts waiting for your input. A reminder about a turn you already saw
  does not beep again.
- **Glow**: a terminal waiting for input has a brighter red glow around its frame, and its parking-tray chip
  glows brighter too.
- **Blinking tabs**: a terminal that came back from the parking tray by itself makes its tab in the zoom strip and
  its project tab at the top blink yellow, at the same moment and rhythm. Select the terminal (click it, its tab,
  or move focus to it) to stop the blink. A red context alert takes the place of the blink, and a warning flag you
  set by hand stays solid yellow. With reduced motion turned on in the system, or on Linux, the tabs stay solid
  yellow instead of blinking.

## Parked strip: reordering and picking from the keyboard (Alt+U)

- **Drag a pill onto another** and the two swap places; every other pill stays where it was, on this shelf and
  on every other one. The order holds while other terminals park and unpark: a terminal you park later joins
  the end, and one you unpark leaves the others where they were. The order lasts until the app closes. A
  plain click on a pill still restores its terminal; a drag never does.
- **Alt+U** moves the cursor to the first pill. **← →** pick a pill, and **Enter** restores its terminal while
  the cursor stays in the strip on the next pill (or the one before it, at the end of the row), so several
  terminals can be restored in a row.
- **Alt+U** again, or **Esc**, leaves the strip and puts the cursor back where it was before. While a terminal is
  zoomed, each restored terminal takes over the zoom, so leaving puts the cursor in the last one restored.
- Restoring the last pill leaves the strip and puts the cursor in that terminal, the same as clicking it.
- **While a terminal is zoomed**, the parked strip stays visible below it: the zoomed terminal ends above the
  strip and never covers a pill. The strip still scrolls sideways, with no scroll bar showing.

## Parking: which notifications bring a parked terminal back

Claude Code sends a notification with a type. Maestro reads the type to decide whether a parked terminal comes back
into the grid.

- **Brings it back (its status turns to waiting for you):** a permission prompt (`permission_prompt`), a question
  dialog from an MCP server (`elicitation_dialog`, `elicitation_url_dialog`), and a usage-limit wait that will not
  resume by itself, so you must resume it by hand (`quota_auto_resume_stale`, `quota_auto_resume_disabled`).
- **Never brings it back, and the status stays as it was:** sign-in done (`auth_success`), an MCP question answered
  (`elicitation_complete`, `elicitation_response`), a background agent that finished or needs input in agent view
  (`agent_completed`, `agent_needs_input`), a usage-limit wait that resumed by itself (`quota_auto_resume_fired`),
  and a plugin's own message (`plugin_notification`).
- **The 60-second reminder** (`idle_prompt`) repaints the status but never brings a parked terminal back.
- **A type Maestro does not know yet**, or a notification with no type, still counts as a wait and brings the
  terminal back, so a new kind of prompt is never missed. Its type name is written to the app log as
  `unknown type`.

## Parking: when a parked terminal comes back at a turn end

When the agent ends its turn, Claude Code lists the work it left running: background commands, subagents, monitors,
workflows, scheduled wakeups and loops. Maestro counts that list to decide whether a parked terminal comes back.

- **Stays parked, status green ("working"):** the list still holds running work. The status line names it, for
  example "Waiting on 1 background command". This holds for as long as the work runs, even past 30 minutes,
  until the agent's next turn end or until the agent's process ends.
- **Comes back (status turns to waiting for you):** the list is empty, so the agent has really finished.
- **Comes back even while work runs:** the agent's last message ends with a question mark (spaces and new lines
  after it do not count). It asked you something in plain text.
- **An older Claude Code that sends no list** (or a list Maestro cannot read): Maestro counts the background work
  it saw in the conversation file instead, as before. That count stops trusting work after 30 minutes, and the
  terminal then comes back with "Background work stopped reporting" or "Subagents stopped reporting".
- **The agent reported "finished" itself during that turn:** the terminal shows done and comes back, even when
  its last message ends with a question mark.

## Parking: every new question brings a parked terminal back

- **Each new question brings it back**, even when its status already showed waiting for you: the agent's question
  dialog, a new permission prompt, a turn end that waits for you, a "finished" report and an error. Parking the
  terminal again keeps it parked only until the next such question.
- **The 60-second reminder does not count**: a terminal you park again after a turn end stays parked when the
  reminder arrives.
- **A question right after "finished"**: when the agent reports it finished and then opens its question dialog,
  the status turns to waiting for you and the terminal comes back.

## Work Journal header: Today and the page actions menu

- The header shows **Previous day**, the page title, the **page actions** button (three dots, right of the title),
  **Next day** and **Today**. The same header shows in the side pane and in the pop-out window.
- **Today** goes to today's page from any other date, earlier or later.
- The **page actions** menu holds Jump to date, New page for a date, Delete page, Report and Pop out. Pop out is
  not in the menu inside the pop-out window. An action that cannot run now (Delete page on a day with no page, or
  Delete and New page while a restore runs) is greyed out and skipped.
- **Keyboard**: on the page actions button, Enter, Space or ↓ opens the menu on its first action, and ↑ on its
  last. In the menu, ↑ and ↓ move (wrapping round), Home and End go to the first and last action, Enter or Space
  runs the action, and Esc closes the menu and puts the cursor back on the button. Tab closes the menu and moves
  on. A click anywhere else also closes it.
- Jump to date and New page for a date open their date row under the header with the cursor already in the date
  field, so a date can be typed straight away.

## Work Journal report: one heading per project, dated bullets

- Page actions → Report makes the supervisor report for a date range. It has no overview paragraph and no theme
  sections: one heading per project, the project with the most bullets first, and work with no project (a
  meeting, helping someone) under a last heading **Other**.
- The projects come from the entry cards' project chips. A heading that names no card's project goes under Other,
  so pages written before cards (no chips) give a report under Other only.
- Inside each project the bullets run oldest day first. Each starts with its day, like `Mon 3 Nov — …`, plus the
  time (`Mon 3 Nov, 14:20 — …`) only when it rests on exactly one timed entry. Work from several days lists each
  day with no time (`Mon 3 Nov, Wed 5 Nov — …`) and sorts by its first day.
- A date Claude gives outside the chosen range is left out; a bullet with no date left still shows, without a
  date, at the end of its project.
- The wording rules (the page's own words, no added praise words, first person, past tense), the page's look and
  the date range dialog are unchanged.

## Work Journal backup: on close, and a readable copy

- The backup still runs once a day (checked every hour while Maestro is open) and from **Back up now** in Settings.
  It now also runs once when Maestro closes, right after the journal windows save their last text, so the day's last
  writing reaches the backup.
- The close backup waits at most 2 seconds. If it fails or takes longer, the reason goes to Maestro's log and
  Maestro still closes. A crash, a forced shutdown or the macOS app-menu Quit skips it.
- It follows the automatic backup's rules: it never replaces a backup another computer wrote, or one this Maestro
  has never written. With no backup folder set, nothing is written.
- Every backup now writes two files in the backup folder: `work-journal.json` (the backup restore reads) and
  `work-journal.md`, a copy you can open in any text editor and search by eye. It holds every page, newest day
  first; an entry card reads `**09:15** project (source) text`, and free notes keep their text and formatting.
- `work-journal.md` is written only together with the JSON, and is never read back: **Restore from backup** reads
  only `work-journal.json`. Editing the Markdown file changes nothing in Maestro.

## Windows: the touch-text "Paste" box is off

- The small white box with **Paste** and **⋯** that the Windows web engine (WebView2) can show after a touch or pen
  long press in a text box is turned off in every Maestro window: the main window, the issue map and the
  Work Journal pop-out.
- When no text cursor is on screen, the web engine also refuses to show it, so it can no longer appear stuck at the
  window's top-left corner.
- Right-click menus, the keyboard menu key and Ctrl+V paste work as before.
- If the box still appears, Maestro cannot close it: the web engine draws it outside the page. Note what you were
  doing and report it.

## Scratch projects: throwaway folders from eagle view

A scratch project is a plain folder (not a git repository) for work that belongs to no real project.

- **Make one:** in eagle view, open the new-terminal list (**Cmd/Ctrl+T**, or the top bar's **+**) and pick
  **+ New scratch project**. The box offers a name such as `scratch-13-nov-1822`; press **Enter** to accept it
  or type another, **Esc** to cancel. A name already taken (in any letter case), or one that is not a valid
  folder name (empty, `.` or `..`, ending with a dot, a reserved name such as `con`, or holding
  `< > : " / \ | ? *`), is refused with a short message in the box and nothing is made.
- Maestro makes the folder inside the scratch folder, opens it as a project tab with a small flask mark, and adds
  a terminal card to it.
- **See them all:** the **Scratch projects** pill in the same list shows how many there are; click it for every
  scratch folder, open or kept, with its age. Click a row to add a terminal to it (its tab opens first if it was
  closed). The bin icon asks **Delete? Yes / No**; Yes closes its tab and terminals first, then deletes the folder.
- **Delete or keep:** closing a scratch project's last terminal (Stop All included), or its tab, asks "Delete the scratch project's
  files, or keep them?". **Keep** leaves the folder (closing the tab when that is what you asked); **Delete**
  removes the folder and its files and closes the tab. Esc or the close button answers neither. Closing one of
  several terminals, or any terminal of a normal project, never asks; quitting Maestro never asks either.
- **Where they live:** Settings → **Scratch projects** → **Scratch folder**. The default is `Maestro Scratch` in
  your home folder, made on first use. **Choose folder** picks another one and the pill then lists that folder's
  scratch projects; **Use default** goes back.
- **Only folders Maestro made count.** Maestro leaves a small hidden file, `.maestro-scratch`, in every scratch
  project it makes. A folder directly inside the scratch folder without that file is never listed, gets no flask
  mark and no Delete-or-keep question, and Maestro refuses to delete it ("Maestro didn't make that folder as a
  scratch project, so it won't delete it."). So pointing the scratch folder at a folder full of real work is safe.
- Delete removes only the folder. Claude Code's own conversation records and Maestro's History rows stay, but
  those rows can no longer be resumed.

## Crash recovery: bringing terminals back after an unexpected stop

- While Maestro runs it keeps a list of the open terminals in its own app data (`open-terminals/open-terminals.json`
  under Maestro's data folder, never in a project): project, order, name, pin, kind, folder, parked or not, and a
  Claude terminal's conversation id. It changes whenever one of these does, and is
  saved again every minute while terminals are open so its time stays close to a stop.
- **A normal close removes the list:** the close button, Alt+F4, the taskbar close and the macOS **Quit Maestro**
  menu item (Cmd+Q), which now goes through the same quit question as the close button. A list found on start
  therefore means Maestro stopped unexpectedly (a crash, running out of memory, a power cut, Windows shutting down
  or logging off, a kill from Task Manager). A first start or a start after a normal close offers nothing.
- **The offer:** "Maestro stopped unexpectedly", with the day and time of the last save. Every terminal is ticked
  and grouped by project in its order; the top box ticks or unticks all and shows "N of M selected". Each row shows
  the name, Claude or Shell, "was parked", and what comes back. A terminal whose folder is gone is greyed with
  "folder no longer exists" and cannot be ticked. There is no Samurai line: a list saved by an older version lists
  its Samurai terminals like any other.
- **Don't bring back**, the × and Esc remove the list for good; the Claude conversations stay in the History panel.
- **Bring back N** reopens the ticked terminals in their project, in order, with their name and pin, in their
  folder. A Claude terminal continues its conversation (resumed from its own folder, as History does); one whose
  conversation is not found opens as a new Claude session. A plain shell reopens empty.
- A plain shell, and a Claude terminal whose conversation was not found, shows an amber line under its header —
  "Brought back after Maestro stopped. Its earlier content could not be retrieved." — until its × is clicked.
- Terminals that were parked go back on the parked shelf with the "needs you" signal. Nothing is sent to any agent.
- Not restored: eagle tile places and sizes, zoom and focus. "Order" is the order the project opened its terminals.

### After a Maestro update

- **The update prompt:** with terminals open, **Download and Install** first asks "Update Maestro to <version>?":
  "Your N open terminals will close and come back after the update.", then three points: whatever they are doing
  right now is cut off, so make sure none is doing critical work; Claude conversations come back, the step that was
  running does not; plain shells come back empty, in the same folder. **Not now** changes nothing; **Update and
  restart** installs. With no terminals open the update installs straight away, as before.
- Closing for the update keeps the list of open terminals and marks it "bring back after update" instead of
  removing it. A list Maestro is still asking about from an earlier unexpected stop is left as it was.
- **On the start after the update** every terminal in the marked list comes back with no dialog, under the crash
  recovery rules above: a Claude terminal continues its conversation, a plain shell reopens empty with the amber
  line, parked ones return to the shelf with the "needs you" signal, and one whose folder is gone is skipped. The
  mark is removed as the list is read, so a later start never brings them back unasked again; the start after a
  normal close shows nothing.
- The real update path (installer, relaunch) needs a released build; the first real update is its live check.

## Public page: the website on GitHub Pages

Maestro's public page is <https://nachogl1.github.io/maestro/>. It is the only place with the install steps; the
README links to it.

- **Five pages:** Home (what Maestro does, screenshots, download buttons for the latest release), Installation
  (Windows `.msi`, macOS `.dmg` with the first-launch quarantine step, Linux build from source), Features,
  Troubleshooting and Privacy (what Maestro sends to Claude, and how to switch it off). The footer of every page
  reads "Created by Jack (AngryAnt3201), original project its-maestro-baby/maestro. Adapted by Ignacio "Nacho"
  Gonzalez. Licensed under MIT.", with links to Jack's GitHub profile, the original project and the MIT licence;
  the Home page footer also links Installation, Features, Troubleshooting, Privacy and the source code.
- **Home page animation:** a three.js scene of ember-red terminal tiles that gather into a grid behind the drawing,
  with cherry-blossom petals falling. With "reduce motion" set in the operating system it shows one still frame;
  without JavaScript or WebGL the page shows a plain background and all its content.
- **Samurai theme:** black, one red and white lettering, after the samurai drawing at the top of the README. The
  Home page palette is at the top of `website/assets/css/landing.css`, the docs pages' colours in
  `website/_sass/color_schemes/samurai.scss`, the brush font (Knewave, SIL OFL, licence beside it) in
  `website/assets/fonts/`, and the web-sized drawing in `website/assets/images/maestro-samurai.jpg`.
- **Where it lives:** the Jekyll site in `website/`. The screenshots are in `website/assets/images/screenshots/`;
  the three.js file the Home page loads is `website/assets/js/vendor/three.min.js`, rebuilt with the command at the
  top of `website/_vendor/three-entry.js`.
- **Publishing:** the "Public page" workflow (`.github/workflows/pages.yml`) builds the site on every pull request
  that touches `website/`, and deploys it when such a change reaches `main`. It can also be run by hand from the
  Actions tab on `main`. It needs GitHub Actions turned on for the repository.
- **Build it locally** (Docker, no Ruby needed), from the repository root:

  ```bash
  docker run --rm -v "$PWD/website:/srv/site" -w /srv/site ruby:3.3 \
    bash -c "bundle install && bundle exec jekyll build"
  ```

  The result is in `website/_site/`, built for the `/maestro` base path.

## Workshop: the Summary tab as cards

The Workshop's **Summary** tab now leads with what to improve. A new run's summary is drawn as cards, top to bottom:

- **This week:** one sentence in a red-edged banner naming the week's biggest problem and its fix.
- **Problems:** up to three, worst first, each numbered. Every card says **What** went wrong and **Why it matters**,
  then a green **Fix** box that starts with a verb.
- **Ideas to try:** up to three tips that fix no listed problem, each a title and what to do.
- **What went well:** up to three wins, each with a green tick, a title and one sentence.
- A section with no items is hidden, heading included. The tab is read only: it has no buttons.
- **Failed summary:** when the summary call fails, or its answer misses this shape (a missing part, a fourth item,
  an empty text, not JSON), the run keeps its report and the tab says why there is no summary. Nothing is retried;
  the Real Transcript tab still has the full report.
- **Past runs:** a run from before this change keeps showing its old Markdown summary ("At a glance", ...) as it
  did. Old runs are never summarised again.
- **Where it lives:** each run's folder under the app data `workshop/runs/<id>/` holds `report.html` and, for a new
  run, `summary.json` (an older run has `summary.md` instead).

## GitHub text: HTML is limited to safe formatting

Issue, pull request and discussion details, comments, the Markdown editor preview and the context-doc preview show
HTML written inside GitHub text only as safe formatting: images, tables, collapsible sections (`details` and
`summary`), keyboard keys (`kbd`), `sub` and `sup`, headings, links, lists, code blocks and task-list checkboxes. Any
other HTML element, and every event-handler attribute, is left out of the view; the text on GitHub is unchanged.

## Privacy: Workshop and History summaries ask first

The Workshop and History summaries send the text of your Claude conversations to Claude (through your own Claude
CLI and allowance), so both are off until you say yes.

- **The question:** "Let Claude read your conversations?" shows once, after the automatic-updates question and the
  Work Journal question, never on top of them. People updating from an earlier version get it too. Both switches
  start off. **Save** keeps what the switches say; **Keep both off**, the × and Esc save both as off. Clicking
  outside does nothing. The answer is saved, so the question never comes back.
- **Until it is answered**, neither feature sends anything.
- **Settings → Privacy** (in the General group, after Updates) has the same two switches. A link there opens
  Settings → Work Journal, which has its own switch.
- **Workshop off:** **Run now** is greyed out, **Next run** says Off, and a box says the Workshop is off, with a
  "Turn it on in Settings → Privacy" link that opens Settings at Privacy. Reports already made stay readable. No
  automatic run starts.
- **History summaries off:** each row shows its title (or its first prompt) and its time, with no summary line and
  no "Summarising…". Summaries made earlier are not shown, and no new one is asked for; nothing is deleted.
- **Backend check:** the app's backend refuses a Workshop run or a History summary on its own while the feature is
  off, so a front-end mistake cannot send text.

## Privacy: the usage bar can be switched off

The usage bar at the bottom of the window asks Anthropic's usage endpoint about once a minute how much of your Claude
allowance is left. It sends only your Claude login, no conversation text, so it is on unless you switch it off.

- **Settings → Privacy** lists the **Usage bar** switch first, above Workshop and History summaries, with a line
  saying what it sends. With no saved choice it reads on. The first-run question does not ask about it.
- **Switched off:** no usage request is made, and the bottom of the window shows a small muted "Usage bar off" where
  the bars were, with no refresh button. Clicking it opens Settings at Privacy.
- **Backend check:** the app's backend refuses the usage request on its own once it is told the switch is off; until
  then it allows it, as before.

## MCP servers: secret values stay out of project folders

Starting a Claude terminal no longer copies your MCP servers, or the secret values they hold (keys and tokens in
their `env`), into the project's `.mcp.json`. Maestro writes only its own status server there, plus, in a
worktree, the project's own servers that the worktree's file lacks.

- **Maestro custom servers** (Infra → MCP servers, scope **Maestro custom**) are added to your own Claude Code
  settings, the top-level `mcpServers` of `~/.claude.json` (outside every project), when you save one switched on and
  again when a Claude terminal starts. So they also show up in Claude Code outside Maestro, in every project.
- **Editing, switching off or deleting** a custom server changes or removes the entry Maestro added there, but only
  while that entry still holds exactly what Maestro wrote. An entry of the same name that you wrote or changed
  yourself is never changed or removed; Maestro leaves it alone and keeps using it.
- **User and Local servers** (already in `~/.claude.json`) are not copied anywhere: Claude Code loads them from there
  itself.
- **Project servers** (the project's own `.mcp.json`) and any entry you wrote into that file by hand stay exactly as
  they are.
- **Copies an earlier version left behind:** an earlier Maestro wrote your custom, User and Local servers, with
  their secret values, into the `.mcp.json` of each project you opened. Maestro does not delete those copies, because
  it cannot tell them from entries you wrote yourself. Open each project's `.mcp.json`, remove the entries you did not
  put there on purpose, and replace every key or token they held (make a new one with the service and revoke the old
  one), above all if the file was ever committed or shared: git history keeps the old value.

## Licences: the licence and third-party notices

Maestro ships its own MIT licence and a notices file listing every open-source package, crate and font inside it,
with their licence texts.

- **Settings → Updates**, under **Version**, has a **Licences** row with a **Licence and third-party notices**
  link. Clicking it opens the notices file in the computer's default text viewer. If the file cannot be opened, a
  red line under the row says why.
- **Where the file comes from:** `npm run notices` writes `legal/THIRD-PARTY-NOTICES.txt`, and `npm run tauri build`
  runs it before bundling, so every installer carries it in a `legal/` folder beside the app, with `LICENSE`.
  A release build stops with an error when the file is missing or empty.
- **In a dev build** (`npm run tauri dev`) the link opens the file only when `npm run notices` ran before the app
  was built; otherwise the red line says the file is missing.

## Settings → Changelog: the newest changes first

- Settings → Changelog shows the 5 newest changes, under the day they were made, newest first. A **Show older**
  button under them reveals every change; it is not there when there are 5 changes or fewer.
- Upkeep notes that change nothing you see (lines starting with `Maintenance:`) never show in the list.

## Infra: deleting a standalone skill

- In the Infra tab, open **Plugins & Skills** and hover a project or personal skill to see its red bin button.
- Clicking the bin opens a **Delete Skill** question first, naming the skill and saying it cannot be undone,
  because Maestro removes the skill's whole folder for good (it does not go to the Recycle Bin).
- **Yes** deletes the skill's folder and refreshes the list; **No**, or closing the question, deletes nothing.
- This works on Windows too: an earlier version failed there with "Skill path '…' is not a directory".

## Infra: plugins are installed with Claude Code itself

- The **Plugins & Skills** heading in the Infra tab has only its refresh button: the **Add plugin** button (the small
  `+` beside it) and the plugin marketplace window it opened are gone. Maestro installs no plugins.
- Install a plugin with Claude Code itself, then press refresh in **Plugins & Skills** to see it.
- A plugin folder directly inside `~/.claude/plugins` that holds a `.claude-plugin/plugin.json` (one Maestro
  installed earlier through the marketplace included) shows a red bin button on hover: clicking it deletes that
  folder and refreshes the list.
- A plugin installed with Claude Code itself shows no bin button, and neither does a plugin listed only by a
  project's old `.plugins.json` file.
- Maestro no longer reads or writes its old app-data file `marketplace.json`; the file is left as it is.
- Maestro no longer contacts `raw.githubusercontent.com` for a plugin list.

## Questions before deleting a note or transcript, checking out a commit, or closing an issue

- Four actions now open a real **Yes / No** question first and do nothing until you answer:
  - **Notes:** the cross on a note's tab, or the bin above the open note, asks **Delete Note** (its content is lost).
  - **New terminal card:** the bin on a session under **Resume Previous Session** asks **Delete Session** (the
    transcript cannot be recovered).
  - **Git panel → Commits:** **Checkout** in a commit's details asks **Checkout Commit** (a detached HEAD).
  - **Git panel → Issues:** **Close Issue** in an issue's details asks **Close Issue**.
- **Yes** does the action as before; **No**, or closing the question, changes nothing.
- An earlier version showed no question at all in the desktop app and went ahead at once, as if you had said yes.
