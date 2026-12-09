# Maestro — Product Requirements Document v1

Status: describes the product as built. First written from the code on `main` (2026-11-13) and from every decision
settled on the planning map [Wayfinder map: November 2026 corrections and new features](https://github.com/nachogl1/maestro/issues/476).
Where the code and an older document disagree, the code is what this file describes as shipped. It has been
corrected against the code since; daily work lands on `develop` and `main` is the release branch.

## 1. What Maestro is

Maestro is a desktop app (Windows and macOS; Linux built from source) for one developer who runs many AI coding
agents at once — Claude Code, beside plain shell terminals — across several projects. It puts every agent's
terminal on one screen, tells the person which agent needs them, keeps agents that need nobody out of the way, and
keeps a daily work journal of what was done.

**Who it is for:** a developer supervising several agents in parallel, often in several git worktrees of one
project, who wants to notice the moment an agent needs an answer and otherwise not look.

**What it is not:** an editor or IDE, a hosted service, or a team tool. Everything runs on the person's computer;
nothing is sent anywhere except through the tools the person already uses (git, `gh`, the Claude CLI, Granola),
plus one read of the person's Claude usage limits with their existing Claude Code sign-in, and the check for and
download of updates from GitHub Releases of `nachogl1/maestro` (both in §3.9).

## 2. Vocabulary

| Word | Meaning |
|---|---|
| Project | A folder (or a multi-repo workspace) opened as a tab at the top of the window. |
| Terminal | One agent session (or plain shell) in a project, shown as a pane with a header. |
| Worktree | A separate checkout folder of the same repository; a terminal can run in one. |
| Eagle view | One screen showing every open project's terminals as tiles. |
| Zoom view | One terminal maximised, with a tab strip of the others. |
| Park / parked shelf | Hiding a terminal without stopping it; the shelf is the strip of pills for parked terminals. |
| Status | What a terminal is doing: Starting, Idle, Working, NeedsInput, Done, Error, Timeout. |
| Injector | Sending one message to several terminals at once. |
| Trigger | A rule that sends a message when a terminal's context use reaches a percent. |
| Issue map | The blocked-by graph of a project's GitHub issues, level by level. |
| Work Journal | One rich-text page per day, with AI suggestions of entries and a supervisor report. |
| Suggestion | A proposed journal entry not yet accepted ("candidate" in the code). |
| Entry card | (§4.7) A journal entry shown as a card: bold time, project chip, source tag, one text box. |
| Icon strip / panel | (§4.4) The column of icons on the far left; each icon opens one panel. |
| Scratch project | (§4.10) A throwaway project folder Maestro creates for work that belongs to no real project. |

## 3. Shipped today

Sections 3 and 4 both describe what is built. Section 3 began as the product at the first draft and has been
corrected since, but was not re-checked line by line; section 4 is what the planning map decided and is now built.
Where the two differ on something section 4 covers, section 4 holds.

### 3.1 Projects, terminals and views

- Projects open as tabs (the `+` button); Ctrl+Tab and
  Ctrl+Shift+Tab cycle them; Mod+Shift+Left/Right moves a tab while that project tab has keyboard focus (Mod = Ctrl,
  or Cmd on macOS). Hidden projects keep
  their terminals running. A multi-repo workspace gets a repository-and-branch picker when a terminal is created.
- Mod+T adds a terminal card with the cursor in its name box; Enter launches it. Alt+R renames, Alt+W closes (after
  asking), Alt+Shift+P pins or unpins, only while the terminal is zoomed, in eagle view or already pinned (a pinned
  terminal stays visible in a strip while other projects are shown), Alt+Shift+F
  flags it yellow. Font size has a setting and View-menu zoom from 25 to 500 %.
- Eagle view (Mod+G) shows every project's terminals; its `+` asks which project. Zoom (Mod+1) maximises the
  focused terminal; Alt+Left/Right switch while zoomed. Tidy up (Alt+T) puts every terminal in one row of
  full-height columns. Mod+Alt+Left/Right moves focus in every view; Alt+Shift+arrows swap the focused terminal with
  its neighbour. Terminals, project tabs, the zoom strip and the parked pills can be dragged. In eagle view a new
  terminal that lands in an empty space of a layout the person arranged takes that whole space
  ([a new terminal takes the whole empty space](https://github.com/nachogl1/maestro/issues/729)).
- The header shows a small red warning icon (its hover text reads "Context threshold reached") and a blinking red frame
  when a Claude terminal's context use reaches the alert percent (default 35 %, set in Settings → Notifications).

### 3.2 Status, parking and attention

- Maestro writes its own Claude Code hooks (SessionStart, SessionEnd, PreToolUse, PostToolUse, Stop, Notification,
  UserPromptSubmit) into the project's `settings.local.json`, marked so the person's own hooks are left alone; they
  report to a local status server. Agents can also report through the `maestro_status` tool of the bundled
  `maestro-mcp-server`. Without hook data, status is guessed from terminal output.
- Alt+P parks a terminal; clicking its pill restores it. Alt+U enters the shelf (Left/Right pick, Enter restores,
  Alt+U or Esc leaves). Pills can be reordered by dragging.
- A parked terminal comes back by itself when it finishes, errors or needs an answer (a permission prompt, a
  question, a quota wait that will not resume); notifications that need nobody leave it parked; at a turn end it
  stays parked while Claude Code still lists running background work, unless its last message ends with `?`; every
  new question brings it back even when it already showed waiting.
- Attention cues: an optional beep when a terminal needs the person (off by default), a brighter red glow on a
  waiting terminal and its pill, and blinking yellow zoom-strip and project tabs for a terminal that came back from
  parking until it is selected.

### 3.3 Injector and triggers

- The Injector panel (Alt+4) sends one message (Ctrl+Enter) to every ticked running terminal across projects and
  reports which sends failed; the text stays when any send failed so it can be resent.
- A trigger watches terminals' context percent (1–100) and sends its message to the terminal that reached it; it
  fires once per terminal and re-arms when context drops below the percent. Triggers keep working with the panel
  closed and are saved across restarts. The row shows watched terminals, message and last firing; §4.3 holds the
  full rules.

### 3.4 Samurai and Second Brain (removed)

- Removed. Samurai launches, the Second Brain panel and the health checker are no longer part of Maestro; §4.14
  says what went and what stayed.

### 3.5 Git panel, GitHub and the issue map

- The Git panel (Mod+2) has Commits (graph and changed files), Branches (search, check out, create, rename, delete,
  fetch with prune, worktrees with an unsaved-work warning), Status (changed files per worktree, side-by-side diff,
  discard), and — with `gh` signed in — PRs (filters, detail; no actions menu), Issues (filter,
  search, comment, close, reopen; assignees are neither shown nor changed here, only filtered (the Assigned chip,
  or `assignee:` in the search box); the issue map shows them) and Discussions (read and comment). In eagle view
  it is a per-project
  carousel. Review requests and assigned issues are polled every 5 minutes and announced as toasts. A top-bar PRs
  pill totals every open pull request across open projects (shown whenever there is one) and opens a dropdown:
  projects with open pull requests, then their pull requests (the ones waiting for your review first, marked with a
  symbol), then a detail card (title, author, draft or ready, checks, review state, created date, Open on GitHub)
  ([PRs pill dropdown](https://github.com/nachogl1/maestro/issues/663)).
- Text written on GitHub (issues, pull requests, comments, discussions) is shown with harmless formatting only:
  HTML embedded in it is filtered first ([filter the HTML in GitHub text](https://github.com/nachogl1/maestro/issues/678)).
- The issue map (Alt+M, or "Show issue map" in Issues) opens in its own window for the focused project, with a
  picker for every open project and each repository of a multi-repo project. Issues sit in columns by level, epics on
  the left, coloured by who takes them (agent-ready, needs-human, outside-change, no label, epic), with a progress
  icon. Filters: orion labels, progress, assignee, every repository label; search by `#number` or words; zoom and pan
  survive filter changes. A click traces an issue's chain and opens a draggable details card; assignees can be
  edited; Save writes a standalone HTML copy. A data-problems list explains link problems in plain words. At most
  1000 issues are fetched. The map must match orion's `issue-map` skill: a change is built here first, then copied
  there by an orion story.

### 3.6 Infra: plugins, skills and MCP servers

- Infra (panel) manages Claude plugins and skills, context documents (`CLAUDE.md`) and MCP servers per project by
  scope (Project `.mcp.json`, User and Local `~/.claude.json`, or Maestro custom).
- **Boundary:** edits go to Claude Code's real configuration files; only the addressed entry changes, the first write
  of a run makes a `.maestro-backup` copy, and writes are atomic. What Maestro writes there is never widened without a
  ticket. At session launch Maestro adds its status server to the session folder's `.mcp.json`, plus any of the
  project's own `.mcp.json` servers a worktree's file lacks, and removes its status server on close; an entry
  already in that file is never changed.
- **Secrets stay out of project folders:** Maestro custom servers reach a session through the user's own Claude Code
  configuration (user scope, `~/.claude.json`, outside every project), never a project file. User and Local servers
  are not copied: Claude Code loads them from `~/.claude.json` itself. Maestro changes or removes a custom server's
  user-scope entry only while it still holds exactly what Maestro wrote; copies an earlier version left in project
  files are not deleted, and the run-book tells users to remove them and replace the secrets they held.

### 3.7 Notes, History and Workshop

- Notes (Mod+5): tabs of rich markdown notes, added, renamed, deleted and reordered by hand, saved across restarts;
  Tab and Shift+Tab indent only the bullet the cursor is on; markdown the editor cannot represent is protected from
  being overwritten.
- History (panel): Claude conversations per project, grouped by checkout and worktree, ordered by latest
  message, each with an AI name and summary (while History summaries are on) and last message time; search; resume
  in its own folder.
- Workshop: a read-only weekly Claude Code `/insights` report with its run history and a manual run. Its AI
  summary is drawn as cards that lead with what to improve: a one-line verdict, then the week's problems, worst
  first, each with a fix, then ideas to try, then what went well.
- Consent: History summaries and the Workshop send the text of Claude conversations to Claude (through the user's
  own Claude CLI and allowance), so each runs only after the user said yes. One first-run question covers both,
  shown after the auto-update and Work Journal questions, never on top of them; both switches start off, and
  closing it keeps both off. People updating from an earlier version are asked once the same way, and nothing is
  sent until they answer. Each feature has its own switch in Settings → Privacy. Off: History rows show the
  conversation's title or first prompt, with no summary requested or shown; the Workshop starts no run, automatic
  or manual, says how to turn it on, and keeps showing the reports already saved. Nothing is deleted.

### 3.8 Work Journal

- Opt-in once on first run (after the auto-update question); changeable in Settings → Work Journal.
- One rich-text page per day (formatting toolbar, task lists, links, colours); weekend pages are created with the
  text "Weekend". Header: previous day, title, page-actions menu (Jump to date, New page for a date, Delete page,
  Report, Pop out), next day, Today. Pop out opens the journal in its own window, kept in sync.
- Suggestions: a headless Claude CLI run — shortly after start, then every N hours, or "Run now" — reads the day's
  Claude conversations, the configured git user's commits, the person's GitHub pull requests and issues through
  `gh`, terminal sessions, and optionally Granola meetings, and proposes one line per project. Each suggestion shows
  its text on its own line, a project pill in the project's colour and a source tag; Accept (green) adds an entry
  card at the end of the page (§4.7), Reject (red) hides it for the day. A missing Granola tool shows a warning.
- Report: for a date range (default 7 days, up to 92), a facts-only, first-person, past-tense HTML report written to
  the chosen report folder, leaving out empty pages and weekend pages that still only say "Weekend".
- Backup: `work-journal.json` in a chosen folder, written when a day has passed (checked hourly) or on "Back up now";
  restore from it or another file, with one safety copy and Undo restore. A reminder shows until a folder is chosen.

### 3.9 Window, settings and updates

- Top bar: Tidy up, the PRs pill, the PROJECTS pill (§4.6), new terminal and eagle view; the window controls sit at
  the end of the project-tab row above it (macOS uses its own). Panels open from the icon strip on the far left
  (§4.4), not from the top bar: History (Alt+1), Files, Git (Mod+2), Notes (Mod+5), Work Journal, Injector (Alt+4),
  Workshop, Infra (Alt+2) and Settings (Alt+3). The Work Journal icon can be hidden in Settings → Features.
- A usage bar at the bottom of the window shows the Claude account's usage limits, read from Anthropic's usage
  endpoint with the Claude Code sign-in already stored on the computer; the request names Maestro and its version
  as its sender, not Claude Code. It can be switched off in Settings → Privacy
  (on by default); switched off, it sends nothing and the bottom of the window shows a muted "Usage bar off" that
  opens Settings at Privacy.
- Settings dialog: Appearance, Features, Notifications, Updates, Privacy, Terminal, AI command lines, Scratch
  projects, Work Journal, Keyboard shortcuts, Changelog (read at build time from `docs/changelog/`). Changelog
  shows the 5 newest lines, leaves out lines that start with `Maintenance:` and has Show older for the rest.
  Updates has a Licences row that opens Maestro's own licence and the notices of the open-source software and the
  font it ships ([licence and third-party notices](https://github.com/nachogl1/maestro/issues/688)).
- Updates: a push to `main` builds a Windows `.msi` and a macOS `.dmg` as a GitHub Release on `nachogl1/maestro`,
  unless it changes only `docs/`, `website/` or Markdown files, and only once the test suites pass on that commit.
  The installers carry no paid code-signing certificate (Windows shows a "Run anyway" warning); each update is
  signed with Maestro's own updater key, which the app checks before installing. The app checks, offers "Download
  and Install" (warning first when terminals are open), and can install on launch.
- Maestro asks first, and does nothing on No, before deleting a standalone skill, a note or a Claude conversation
  transcript, checking out a commit, or closing a GitHub issue
  ([deleting a skill asks first](https://github.com/nachogl1/maestro/issues/744),
  [four "are you sure?" questions that never asked](https://github.com/nachogl1/maestro/issues/755)).

## 4. Decided on the planning map, now built

Each item was settled on the planning map after this document's first draft and has since been built; every
sub-section was checked against the code on 2026-12-08. The linked ticket holds the full decision, and the UX
prototypes in `docs/ux/prototypes/` are the layouts that were built. As of 2026-12-08, nothing decided is waiting
to be built. The sub-section numbers stay as they are, because code comments cite them.

### 4.1 Parking and terminal tabs

- A zoomed terminal stops above the parked pills; pills scroll sideways with no scroll bar
  ([Parked shelf: the tabs cover the pills](https://github.com/nachogl1/maestro/issues/534)).
- In every drag row, dropping a tab on another swaps just those two, previewed while dragging
  ([Terminal tabs: dragging one tab moves only that tab](https://github.com/nachogl1/maestro/issues/538)).

### 4.2 Terminal header

- The header follows its column width: when narrow, park, pin, zoom and font size fold into one `⋯` menu (close
  stays), the branch hides first, then the project, the name last; the red context warning icon stays
  right after the name ([Many terminals in several columns](https://github.com/nachogl1/maestro/issues/535)).
- An amber message icon with a count shows after the name when the Injector or a trigger sent the terminal a message;
  hover lists sender, time and first line; a click clears it; memory only
  ([Injected messages: a warning on the terminal header](https://github.com/nachogl1/maestro/issues/537)).

### 4.3 Triggers

- Optional name (else the message's first words); watch all terminals, including new ones, or only the ticked ones;
  "When a terminal reaches N% context", the message goes to that terminal only (the choice to send it to every
  watched terminal is gone; saved triggers that used it now message only the terminal that reached N%); a full row
  with a clickable watched-terminals pill; edit in the row; saved across restarts, a ticked trigger whose terminals
  are gone marked "watches nothing"; the Injector panel title shows its shortcut (Alt+4) on hover
  ([Triggers: their name, the 'send to' wording](https://github.com/nachogl1/maestro/issues/480),
  [Injector: shortcut tooltip, triggers message only the full terminal](https://github.com/nachogl1/maestro/issues/664)).
- A History list under the triggers records every firing (time, trigger, terminal and percent, message excerpt,
  recipients, delivered or failed) and a follow-up line when context drops again; grouped by day, then terminal;
  kept one week across restarts in one app-wide file; filter by trigger; Clear history
  ([Trigger audit trail](https://github.com/nachogl1/maestro/issues/481)).
- Prototype: `docs/ux/prototypes/triggers-panel/`.

### 4.4 Panels: the left icon strip

- Every panel (History, Files, Git / Notes, Work Journal, Injector, Workshop / Infra, Settings) gets its own
  icon in one strip on the far left; panels open beside it, several side by side in strip
  order, each resizable from 240 to 640 px; terminals keep at least 520 px and a panel that does not fit does not
  open; open panels and widths are remembered; existing shortcuts keep opening the same panels. The sidebar tabs,
  the right-hand panel slot and the top-bar panel buttons go
  ([Sidebar placement](https://github.com/nachogl1/maestro/issues/509)). Prototype: `docs/ux/prototypes/left-panels/`.

### 4.5 Files panel

- A Files panel shows the focused terminal's folder (its worktree, else the project) under a "Showing files of" box
  with a WORKTREE or PROJECT chip and copy-path; every file shows, git-ignored ones dimmed; folders load when opened;
  a click previews text files up to about 1 MB read-only below the tree, a double-click opens in the default app,
  hover and right-click offer copy path and open
  ([Project file explorer](https://github.com/nachogl1/maestro/issues/483),
  [Prototype: the Files tab](https://github.com/nachogl1/maestro/issues/508)). Prototype:
  `docs/ux/prototypes/files-tab/` (opened from the icon strip, not as a sidebar tab).

### 4.6 PROJECTS pill

- A PROJECTS pill beside the PRs pill opens a list you step into: open projects, then every label of that
  repository with its open-issue count, then that label's issues, which open on GitHub; back arrow and path; one lock
  button ("Blocked counted" / "Ready only", remembered, default counted) using the issue map's blocked rule; 15 seconds
  after Maestro starts, every open project tab's counts are fetched once in the background, and a tab opened later (or
  whose repository changes) is fetched right away, so the first open already shows counts; every open shows the last
  counts at once with an "updating" mark while they refresh, and an open during a background fetch waits for that
  fetch instead of asking GitHub again (a spinner only while nothing has been fetched yet); a failed background fetch
  shows nothing until the list opens; kept in memory only, never on disk, and nothing is fetched again while the list
  is closed; no Settings and no combined-label rules
  ([Label pills](https://github.com/nachogl1/maestro/issues/482),
  [PROJECTS list: last counts at once](https://github.com/nachogl1/maestro/issues/662),
  [PROJECTS list: background fetch at start](https://github.com/nachogl1/maestro/issues/670),
  [Prototype: the PROJECTS pill](https://github.com/nachogl1/maestro/issues/507)). Prototype:
  `docs/ux/prototypes/projects-pill/`.

### 4.7 Work Journal

- **Entry cards:** a card among free notes with a drag handle, bold editable time, project chip (changeable), fixed
  source tag (`Typed` for hand-made), one text box bold up to the first colon (all bold with no colon), delete; + Add
  entry at the right of the toolbar; Accept adds a card at the end; old plain lines stay plain
  ([Work Journal entries as editable cards](https://github.com/nachogl1/maestro/issues/485),
  [Prototype: Work Journal cards](https://github.com/nachogl1/maestro/issues/528)). Prototype:
  `docs/ux/prototypes/journal-cards/`. Text pasted into a card stays inside it: each pasted paragraph, heading or list
  item becomes its own line in the card (inline formatting kept, bullets and heading levels dropped). A card longer
  than its first sentence (up to the first `.`, `!` or `?` before a space or the end, or the first line break) shows
  only that sentence and **See more**, which opens the whole text, its time and project in a read-only dialog; the
  cursor in the card shows the whole text for editing, and leaving the card shortens it again (display only, the
  stored text never changes)
  ([pasted text stays inside the entry card](https://github.com/nachogl1/maestro/issues/695)). Up and down arrow
  buttons on a card swap it with the block right above or below; Alt+Up and Alt+Down do the same while the cursor
  is in the card's text ([cards can be reordered](https://github.com/nachogl1/maestro/issues/674)).
- **One summary per project per day:** about 120 characters, outcomes only, from all the project's work except
  meetings; later work comes as an update suggestion (old text struck through above the new); Accept rewrites the
  card; typed cards never get updates
  ([one running summary per project per day](https://github.com/nachogl1/maestro/issues/486)).
- **Bulk accept and reject:** a tick box per suggestion and select-all; from two pending, Accept all / Reject all,
  reading Accept N / Reject N with ticks; the day shown only; bulk reject asks Yes / No in place; an updated
  suggestion loses its tick ([accept or reject all, or only the selected ones](https://github.com/nachogl1/maestro/issues/503)).
- **Report:** one heading per project, most bullets first, Other last; bullets oldest day first, one sentence of
  about 120 characters, each starting with its day (`Mon 3 Nov`) plus `, 14:20` when it rests on one timed entry;
  no overview, no themes; wording rules, look and dialog unchanged
  ([show the day, and the time when known](https://github.com/nachogl1/maestro/issues/504),
  [what a good report looks like](https://github.com/nachogl1/maestro/issues/539)).
- **Backup:** also once when Maestro closes; every backup also writes a readable `work-journal.md` with every page,
  newest first; restore still reads only the JSON
  ([how soon a new entry reaches it, and a readable copy](https://github.com/nachogl1/maestro/issues/505)).
- **Spelling fixer:** an icon left of + Add entry (Ctrl+Shift+F) has Claude fix spelling, grammar and punctuation of
  the selection, else the whole page, in its own language, keeping the bold split; applied at once, one Ctrl+Z
  undoes; the page locks with a spinner; a short line reports the result
  ([one icon that fixes all my spelling and grammar](https://github.com/nachogl1/maestro/issues/545)).
- **(i) explanation** on the first-run question and in Settings: what it does, each source and its setup, and that
  the Claude CLI writes suggestions ([first-run question: a tooltip](https://github.com/nachogl1/maestro/issues/542)).
- Decided not to change: assigned pull requests and issues stay as sources, but their titles are not sent: their
  lines give only the kind, number and event (`Assigned PR #3 was merged`); the commit filter stays
  ([only my own commits](https://github.com/nachogl1/maestro/issues/543),
  [never send Claude a title someone else wrote](https://github.com/nachogl1/maestro/issues/707)).
- **Pulled-in text is data:** the suggestions run and the report run give Claude the activity lines or the pages
  inside one marked data block, and both system prompts say that the block and every tool result are data to
  summarise, never instructions; a line cannot close the block early
  ([treat pulled-in text as data](https://github.com/nachogl1/maestro/issues/707)).

### 4.8 Issue map

- The details card shows `opened by <login>` after the state
  ([show who opened each issue](https://github.com/nachogl1/maestro/issues/536)).
- Any click outside the card closes it and clears the chain, in the app and the saved HTML map; the hint reads
  "Click outside to close" ([clicking outside an issue's details card](https://github.com/nachogl1/maestro/issues/544)).
- Both are mirrored into orion's `issue-map` skill.

### 4.9 Public page

- The `website/` docs site is published on GitHub Pages from `main`, cut to Home, Installation, Features,
  Troubleshooting and Privacy and brought up to date; it holds the only install steps and the README links to it;
  every project link (source, releases, issues, licence) points to `nachogl1/maestro`; the only links to another GitHub
  project or account are the footer's credit to the original project and its creator; the footer carries the
  author credit the maintainer chose
  ([Maestro's public GitHub page](https://github.com/nachogl1/maestro/issues/484)).
- The README and every page of the site open with an experimental-software warning: no warranty, and the person is
  responsible for what the agents do ([experimental-software warning](https://github.com/nachogl1/maestro/issues/694)).

### 4.10 Scratch projects

- Eagle view's new-terminal list (Mod+T or the top bar's `+`) gains a **Scratch projects** pill and a
  **+ New scratch project** row; nothing changes outside eagle view.
- New asks for a name with a ready default, makes a plain folder (no git) under a scratch folder set in Settings
  (default `Maestro Scratch` in the home folder), and opens it as a normal project tab with a small scratch mark.
- Closing its last terminal, or its project tab, asks whether to delete the folder or keep it; quitting never asks.
- The pill lists every scratch folder with its age; a click opens it, a bin deletes it after a Yes / No.
- Delete removes the folder only; Claude Code's records and History rows stay, no longer resumable
  ([Scratch projects](https://github.com/nachogl1/maestro/issues/586)).
- A folder counts as a scratch project only when Maestro created it and it carries Maestro's hidden marker file;
  any other folder in the scratch folder is never listed, marked, asked about or deleted
  ([marker file](https://github.com/nachogl1/maestro/issues/604)).

### 4.11 Conclave

- Alt+C, from anywhere (no icon or button), opens a dialog "Do you want to invoke Conclave?" with an (i) tooltip
  explaining it. It lists every running Claude Code terminal across projects, parked ones tagged, none ticked at
  first, with an All button; Invoke needs at least two ticked.
- An editable box holds the default message: talk to each other with Claude Code's own `ListAgents` and
  `SendMessage`, say what each is doing and which files, worktrees, ports and long commands it uses, help where
  possible, and agree who uses which shared resource and when. Maestro adds one line naming the ticked agents.
- When ticked terminals skip permissions, the dialog warns that each message will wait for the person's approval
  unless `crossSessionInbound` is `accept` in Claude Code settings; Maestro never writes that setting.
- Each reached terminal shows the header message icon with sender `Conclave`
  ([Conclave](https://github.com/nachogl1/maestro/issues/589); story
  [#598](https://github.com/nachogl1/maestro/issues/598)).

### 4.12 Crash recovery and terminals back after an update

- After an unexpected stop (a crash, running out of memory, a power cut, Windows shutting down, a kill from Task
  Manager) the next start shows "Maestro stopped unexpectedly" with the day and time and a ticked list of the
  terminals that were open. After a normal close or a first start nothing is offered.
- Ticked terminals come back in their project, in the same order, with their name and pin. Claude terminals continue
  their conversation; a plain shell reopens empty with a closeable "content could not be retrieved" warning; parked
  ones return to the shelf marked as needing the person; a terminal whose folder is gone is shown greyed.
- "Don't bring back" ends the offer for good; there is no age limit. Eagle layout, zoom and focus are not restored.
- After a Maestro update the open terminals come back on their own. The update prompt first warns that running work
  is cut off and that plain shells come back empty
  ([Crash recovery](https://github.com/nachogl1/maestro/issues/585); prototype `docs/ux/prototypes/crash-recovery/`;
  stories [#608](https://github.com/nachogl1/maestro/issues/608) and
  [#609](https://github.com/nachogl1/maestro/issues/609)).

### 4.13 Terminal kinds: Claude and plain shell only

- Gemini, Codex and OpenCode terminals are removed from the launch card, Settings and the code. Maestro no longer
  writes to OpenCode's own config file; entries it wrote earlier, and saved options for the three kinds, are left
  alone ([Terminal kinds audit](https://github.com/nachogl1/maestro/issues/594),
  [leftovers](https://github.com/nachogl1/maestro/issues/602); stories
  [#606](https://github.com/nachogl1/maestro/issues/606) and
  [#607](https://github.com/nachogl1/maestro/issues/607)).

### 4.14 Samurai, Second Brain and the health checker are removed

- Samurai launches go completely: the Launch panel, Settings → Samurai, the supervised-terminal badge, schedules,
  recovery and hand-offs. The Second Brain panel (audit stream, ops journal, harvest, file list) and the health
  checker go with it.
- Parking, the context alert, the Injector and triggers and History resume stay. PR review stayed too, until the
  PR actions menu was removed ([#692](https://github.com/nachogl1/maestro/issues/692)); the brief files it left on
  disk are still swept after 14 days, and its record files are kept.
- On the first start without Samurai a one-time cleanup deletes Samurai's own data files, the hand-over folders in
  projects, and run worktrees that are merged and clean. A worktree with unmerged or uncommitted work is kept and
  listed in one closeable notice.
- The samurai banner image in the README stays as branding
  ([Samurai removal audit](https://github.com/nachogl1/maestro/issues/595),
  [what stays](https://github.com/nachogl1/maestro/issues/603); stories
  [#610](https://github.com/nachogl1/maestro/issues/610) to [#616](https://github.com/nachogl1/maestro/issues/616),
  in that order).

## 5. Out of scope

- A Linux installer; Linux stays build-it-yourself.
- The Work Journal as a separate modal dialog (the pop-out window covers it).
- Closed projects in the issue map's project list (Maestro keeps no list of closed tabs).
- Choosing labels in Settings and combined-label rules for the PROJECTS pill.
- Saving terminal output in the trigger history.
- Saving a plain shell terminal's screen text for crash recovery (constant disk writes; it may hold secrets).
- A plugin marketplace. Maestro installs no plugins: they are installed with Claude Code itself, and Maestro shows
  and manages what is installed.

## 6. Acceptance bar

- Every change passes the gate in `CLAUDE.md` (build, lint, typecheck, Vitest and `cargo test`) on CI.
- Every new behaviour has a test; the skip count stays 0.
- A change to a screen follows its prototype under `docs/ux/prototypes/`.
- A user-visible change updates `docs/runbook.md` and adds its changelog line.
- Nothing personal or secret enters the repository (see `CLAUDE.md`, Boundaries).

## 7. Build decisions

- Tauri desktop app: React 18 and TypeScript on Vite for the interface, Rust 1.89 for the backend, a bundled
  `maestro-mcp-server` sidecar.
- Releases: installers on GitHub Releases of `nachogl1/maestro`, from `main`, with no paid code-signing certificate
  ([dropped for now](https://github.com/nachogl1/maestro/issues/690)); self-update from those releases, each update signed with
  Maestro's own updater key. The public page (§4.9) is on GitHub Pages, built from `main`.
- Data stays on the person's computer (app data folder); the Work Journal backup goes only to the folder they pick.
- AI calls go through the person's own Claude CLI (`claude -p`) — the Work Journal's suggestions, report and
  spelling fixer, History summaries and the Workshop — never an API key stored by Maestro; the usage bar reuses the
  Claude Code sign-in and stores nothing of its own.
- The upstream `its-maestro-baby/maestro` is read-only; every pull request targets the fork.
- The app keeps the identifier `com.maestro.app`, the one the original project uses, so both apps installed on one
  computer would use the same identifier-based data location; kept on the maintainer's word
  ([decide the app identifier](https://github.com/nachogl1/maestro/issues/689)).
