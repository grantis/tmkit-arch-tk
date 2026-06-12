================================================================
TKKIT SUITE - BUILD SPECIFICATIONS
Distribution: Engineering Teams
Version: 1.0
================================================================

OVERVIEW
--------
tkkit is a suite of terminal applications forming a complete
operating environment for Arch Linux. All apps share the same
design language, config directory, and theme system.

Target user: teenagers and young people learning Linux for the
first time. Every app must be approachable, keyboard driven,
and work on a fresh Arch install with zero config required.

SHARED STANDARDS (applies to every app)
----------------------------------------
Language:     Rust
TUI library:  Ratatui 0.26
Input:        Crossterm 0.27
Config:       TOML via the toml crate
Storage:      JSON via serde_json
Dates:        chrono 0.4 with serde feature
IDs:          uuid 1.x with v4 feature
Errors:       anyhow 1.x - never panic, plain English messages

Config root:  ~/.config/tkkit/
App configs:  ~/.config/<appname>/config.toml
App data:     ~/.config/<appname>/<data>.json

Theme file:   ~/.config/tkkit/theme.toml (shared, read by all apps)
Theme struct: identical across all apps - see THEME section below

Binary location: /usr/local/bin/<appname>
Install method:  cargo build --release, copy binary

THEME SYSTEM (implement identically in every app)
--------------------------------------------------
Each app has a theme.rs with this struct:

  pub struct Theme {
    pub bg:           Color,  // #1e1e2e
    pub surface:      Color,  // #313244
    pub surface2:     Color,  // #45475a
    pub text:         Color,  // #cdd6f4
    pub muted:        Color,  // #6c7086
    pub accent:       Color,  // #cba6f7  (mauve - selected/active)
    pub blue:         Color,  // #89b4fa  (info, links)
    pub green:        Color,  // #a6e3a1  (success, done)
    pub yellow:       Color,  // #f9e2af  (warning, dates)
    pub peach:        Color,  // #fab387  (medium priority)
    pub red:          Color,  // #f38ba8  (danger, high priority)
    pub teal:         Color,  // #94e2d5  (special)
  }

  impl Theme {
    pub fn load() -> Self {
      // 1. start with catppuccin mocha defaults above
      // 2. check ~/.config/tkkit/theme.toml
      // 3. override any matching keys
      // 4. return merged theme
    }
  }

SHARED UX RULES
---------------
- Footer bar on EVERY screen showing available keys
- ? always opens help overlay listing every key in plain English
- Empty states are friendly and suggest the next action
- First run creates a welcome file explaining the app
- All errors in plain English, shown in status bar not stderr
- q always quits, Esc always cancels/goes back
- hjkl AND arrow keys always work for navigation
- Enter always confirms, Esc always cancels

================================================================
TEAM 1: tkcal (Calendar)
================================================================

BINARY: tkcal
DATA:   ~/.config/tkcal/events.json
CONFIG: ~/.config/tkcal/config.toml

DATA STRUCTURE
{
  "events": [{
    "id": "uuid-v4",
    "title": "dentist",
    "date": "2026-06-15",
    "time": "14:00",
    "duration_mins": 60,
    "notes": "",
    "recurring": null
  }]
}

VIEWS (Tab cycles between them)
1. Month  - full calendar grid, dots on days with events
2. Week   - 7 columns, events listed under each day
3. Day    - full screen for selected day, all events listed

NAVIGATION
Arrow keys    move between days
Tab           cycle views
a             add event (modal form)
d             delete selected event (confirm prompt)
e             edit selected event
/             search events
g             Google sync config screen
q             quit
?             help overlay

ADD EVENT MODAL
Fields: Title, Date (YYYY-MM-DD), Time (HH:MM), Duration (mins), Notes
Tab between fields, Enter save, Esc cancel
Date pre-filled with currently selected day

SEARCH
/ opens search bar at bottom
Fuzzy match on event titles across all dates
Arrow keys navigate results
Enter jumps to that date in month view
Esc closes search

GOOGLE SYNC CONFIG SCREEN (g key)
UI only - no actual OAuth in v1
Fields: Google account email, Calendar name, Sync interval (mins),
        Local storage path
Save button writes to ~/.config/tkcal/gcal.toml
Shows these exact commands for manual setup:
  sudo pacman -S vdirsyncer khal
  vdirsyncer discover
  vdirsyncer sync

MONTH VIEW LAYOUT
┌─────────────────────────────────────┐
│  < June 2026 >              [?]help │
├────┬────┬────┬────┬────┬────┬───────┤
│ Su │ Mo │ Tu │ We │ Th │ Fr │ Sa    │
├────┼────┼────┼────┼────┼────┼───────┤
│    │  1 │  2 │  3 │  4 │  5 │  6    │
│    │    │    │  ● │    │    │       │
├────┼────┼────┼────┼────┼────┼───────┤
│  7 │  8 │  9 │[10]│ 11 │ 12 │ 13   │
│    │    │    │ ●● │    │    │       │
└─────────────────────────────────────┘
│ Events for Monday June 10            │
│  09:00  standup (30m)               │
│  14:00  dentist (60m)               │
└─────────────────────────────────────┘
[ a:add  d:del  e:edit  /:search  g:gcal  Tab:view  q:quit ]

CLI INTERFACE
tkcal                       open TUI
tkcal add "dentist" 2026-06-15 14:00
tkcal today                 print today's events as plain text
tkcal week                  print this week's events as plain text
tkcal search "dentist"      print matching events as plain text

CRATES
ratatui, crossterm, serde/serde_json, chrono, uuid, toml, anyhow

PROJECT STRUCTURE
tkcal/src/
  main.rs       CLI args, launch TUI
  app.rs        App state, event loop
  ui.rs         All Ratatui rendering
  calendar.rs   Date logic, event queries
  storage.rs    Read/write events.json
  gcal.rs       Google sync config screen
  theme.rs      Theme loading (shared pattern)
Cargo.toml

================================================================
TEAM 2: tknotes (Notes - Obsidian in the terminal)
================================================================

BINARY: tknotes
NOTES:  ~/notes/*.md  (plain markdown files, user owns them forever)
INDEX:  ~/.config/tknotes/index.json  (cache, rebuilt on startup)
CONFIG: ~/.config/tknotes/config.toml

config.toml defaults:
  notes_dir      = "~/notes"
  editor         = "nvim"
  daily_template = ""
  theme          = "catppuccin-mocha"

INDEX STRUCTURE
{
  "notes": [{
    "id": "uuid-v4",
    "filename": "2026-06-12.md",
    "title": "June 12 2026",
    "path": "/home/user/notes/2026-06-12.md",
    "tags": ["daily", "work"],
    "links": ["project-atlas", "standup"],
    "modified": "2026-06-12T14:00:00",
    "preview": "first 100 chars..."
  }]
}

THREE-PANE LAYOUT (default)
┌──────────────┬─────────────────────┬──────────────────┐
│ Notes        │ June 12 2026        │ Backlinks        │
│──────────────│─────────────────────│──────────────────│
│ > 2026-06-12 │ # June 12 2026      │ Links here:      │
│   project-at │                     │ > standup        │
│   standup    │ Today I worked on   │ > weekly-review  │
│   ideas      │ [[project-atlas]]   │                  │
│              │ and fixed #bug      │ Tags:            │
│              │                     │ #daily #work     │
│              │ ## Tasks            │ #bug             │
│              │ - [x] deploy        │                  │
│              │ - [ ] write tests   │                  │
└──────────────┴─────────────────────┴──────────────────┘
[ n:new  d:daily  e:edit  /:search  t:tags  Tab:pane  q:quit ]

NAVIGATION
j/k arrows    move through note list
Tab           cycle pane focus
Enter / e     open note in $EDITOR
n             new note (title prompt, then open in editor)
d             open/create today's daily note
r             rename note
D             delete note (confirm)
/             full text search
t             tag filter picker
l             follow [[link]] under cursor
b             go back (link history)
q             quit
?             help overlay

DAILY NOTE
Press d → auto-creates ~/notes/YYYY-MM-DD.md if not exists
Default template if none configured:
  # <Weekday> <Date>

  ## Today


  ## Notes


  ## Done

WIKI LINKS
[[note name]] syntax recognised in all notes
Links highlighted in preview pane
l follows link under cursor
Right pane shows all notes linking TO current note
Index tracks all links for instant backlink lookup

TAGS
#tag anywhere in note body is a tag
Right pane lists all tags in current note
t opens tag filter - all tags listed, select to filter
Tags shown as badges in note list

FIRST RUN
Creates ~/notes/welcome.md explaining how tknotes works
Written in plain English aimed at a teenager

CLI INTERFACE
tknotes                     open TUI
tknotes new "my note"       create and open in $EDITOR
tknotes daily               open/create today's note
tknotes search "query"      print matching notes as plain text
tknotes list                list all notes as plain text
tknotes tags                list all tags with note counts

CRATES
ratatui, crossterm, serde/serde_json, chrono, uuid, toml,
anyhow, walkdir, fuzzy-matcher, pulldown-cmark, slug

PROJECT STRUCTURE
tknotes/src/
  main.rs       CLI args, launch TUI
  app.rs        App state, event loop, pane focus
  ui.rs         All Ratatui rendering - three panes
  notes.rs      Note struct, create/read/delete/rename
  index.rs      Build and query notes index
  search.rs     Full text fuzzy search
  links.rs      Wiki link parsing, backlink tracking
  tags.rs       Tag extraction and filtering
  storage.rs    File I/O, index cache
  theme.rs      Theme loading
  editor.rs     Launch $EDITOR, handle return
Cargo.toml

BUILD PRIORITY
1. Three-pane layout + note list + preview rendering
2. New note + daily note creation
3. $EDITOR integration
4. Wiki link highlighting and following
5. Full text search
6. Tag extraction and filtering
7. Backlinks panel
8. CLI commands
9. (stretch) ASCII graph view of note connections

================================================================
TEAM 3: tktasks (Task Manager)
================================================================

BINARY: tktasks
DATA:   ~/.config/tktasks/tasks.json
CONFIG: ~/.config/tktasks/config.toml

DATA STRUCTURE
{
  "tasks": [{
    "id": "uuid-v4",
    "title": "fix login bug",
    "status": "todo",
    "priority": "high",
    "due": "2026-06-15",
    "project": "work",
    "tags": ["bug", "auth"],
    "notes": "",
    "created": "2026-06-12T09:00:00",
    "completed": null
  }]
}

status values:   todo | doing | done | cancelled
priority values: high | medium | low | none

KANBAN LAYOUT (default view)
┌─────────────────┬──────────────────┬─────────────────┐
│ TODO       (12) │ DOING        (3) │ DONE        (8) │
├─────────────────┼──────────────────┼─────────────────┤
│ ● fix login bug │ ● write tests    │ ✓ deploy v2     │
│   work #auth    │   work           │   work          │
│   due: tomorrow │                  │                  │
│                 │ ● update readme  │ ✓ team meeting  │
│ ● dentist appt  │   docs           │                  │
│   due: friday   │                  │                  │
└─────────────────┴──────────────────┴─────────────────┘
[ a:add  e:edit  Space:advance  D:del  /:search  v:view  q:quit ]

VIEWS (v cycles between them)
1. Kanban   - three columns todo/doing/done
2. List     - flat list sorted priority then due date
3. Today    - only tasks due today or overdue
4. Project  - grouped by project name

NAVIGATION
j/k arrows      move between tasks
Tab/Shift+Tab   move between kanban columns
Space           advance status (todo→doing→done)
a               add task (quick input bar)
e               edit task (full modal form)
D               delete task (confirm)
p               cycle priority
/               search
v               cycle views
f               filter menu
s               sort menu
c               clear completed (confirm)
q               quit
?               help overlay

QUICK ADD (press a)
User types naturally at bottom bar:
  "dentist friday 2pm high"
  "fix login bug work #auth due:tomorrow high"
  "buy milk personal low"

Parser extracts and confirms before saving:
  "Adding: fix login bug | project:work | due:tomorrow | priority:high"
  "Enter to confirm, Esc to edit"

Parser recognises:
  Due dates:  today/tomorrow/monday.../YYYY-MM-DD/2pm/14:00
  Priority:   high/medium/low or h/m/l
  Project:    project:name or matches existing project names
  Tags:       #tag syntax

EDIT FORM (press e)
Modal popup - fields: Title, Status, Priority, Due, Project, Tags, Notes
Tab between fields, Enter save, Esc cancel

PRIORITY COLORS
High:   #f38ba8  (red)
Medium: #fab387  (peach)
Low:    #a6e3a1  (green)
None:   #6c7086  (muted)

DUE DATE COLORS
Overdue:    #f38ba8 + ! indicator
Due today:  #fab387
Due soon:   #f9e2af  (within 3 days)
Future:     #6c7086

CLI INTERFACE
tktasks                           open TUI
tktasks add "fix bug" due:tomorrow high project:work
tktasks today                     print today's tasks as plain text
tktasks list                      print all open tasks
tktasks done <short-id>           mark task done
tktasks projects                  list all projects

Task IDs are first 8 chars of UUID for easy CLI use.

CRATES
ratatui, crossterm, serde/serde_json, chrono, uuid, toml,
anyhow, nom (natural language parser for quick add)

PROJECT STRUCTURE
tktasks/src/
  main.rs       CLI args, launch TUI
  app.rs        App state, event loop
  ui.rs         Kanban + other views
  tasks.rs      Task struct, status transitions
  parser.rs     Natural language quick-add parser
  storage.rs    Read/write tasks.json
  filter.rs     Search, filter, sort logic
  theme.rs      Theme loading
Cargo.toml

================================================================
TEAM 4: tkmix (Audio Mixer)
================================================================

BINARY: tkmix
CONFIG: ~/.config/tkmix/config.toml
BACKEND: PipeWire via pw-cli / pipewire Rust crate

CONCEPT
A real mixer feel in the terminal. Vertical faders, stereo VU
meters per channel, pan knob, mute/solo buttons, per-channel EQ.
Reads live PipeWire sinks, sources, and app streams.
Changes apply immediately to the running audio server.

CHANNEL TYPES
- Sinks (outputs):   speakers, headphones, HDMI
- Sources (inputs):  microphone, line-in
- App streams:       firefox, ncspot, mpv, any running app
- Master:            system master volume

LAYOUT
┌──────────────────────────────────────────────────────┐
│ tkmix  ·  pipewire  ·  48kHz  ·  2.1% cpu           │
├────────┬────────┬────────┬────────┬────────┬─────────┤
│ master │speaker │headphn │firefox │ ncspot │   mic   │
│ output │  sink  │  sink  │  app   │  app   │  input  │
│        │        │        │        │        │         │
│  pan:C │ pan:C  │ pan:C  │ pan:L5 │ pan:R3 │  pan:C  │
│        │        │        │        │        │         │
│  ║  ║  │  ║  ║  │  ║  ║  │  ║  ║  │  ║  ║  │  ║  ║  │
│  ▓  ▓  │  ▓  ▓  │        │  ▒  ▒  │  ▓  ▓  │  ▒  ▒  │ VU
│  ▓  ▓  │  ▓  ▓  │  MUTE  │  ▒  ▒  │  ▓  ▓  │  ▒  ▒  │
│  ▓  ▓  │  ▓  ▓  │        │  ▒  ▒  │  ▓  ▓  │  ▒  ▒  │
│  ═══   │  ═══   │  ═══   │  ═══   │  ═══   │  ═══   │ fader
│  ▓  ▓  │  ▓  ▓  │        │        │  ▓  ▓  │        │
│  85    │  90    │  60    │  75    │  80    │  65    │ vol%
│ [M][S] │ [M][S] │ [M][S] │ [M][S] │ [M][S] │ [M][S] │
└────────┴────────┴────────┴────────┴────────┴─────────┘
[ ←→:channel  ↑↓:volume  m:mute  s:solo  ,:pan←  .:pan→  e:eq  r:reset ]

NAVIGATION
Arrow left/right   select channel
Arrow up/down      volume +/- 2
m                  toggle mute
s                  toggle solo (mutes all others)
, (comma)          pan left 5
. (period)         pan right 5
e                  toggle EQ panel for selected channel
r                  reset channel to defaults
Tab                cycle section (outputs/inputs/apps)
a                  add virtual sink (advanced)
q                  quit
?                  help overlay

VU METERS
- Stereo (L/R) per channel
- 16 segments per meter
- Green:  0-65% of peak
- Yellow: 65-85% of peak
- Red:    85-100% (clipping warning)
- Animate at ~60fps reading real PipeWire levels
- Muted channels show no activity

FADER
- Vertical representation of volume 0-100
- Position moves in real time as you adjust
- Knob block shows current position clearly
- Master fader larger/taller than channel faders

PAN CONTROL
- Shown above fader as L--C--R indicator
- , and . move in steps of 5
- C = center, L10 = 10 left, R10 = 10 right
- Applies balance to stereo output

EQ PANEL (press e on any channel)
Four-band EQ shown below channel fader:
  Lo:   100Hz  (-12 to +12 dB)
  Mid:  1kHz   (-12 to +12 dB)
  Hi:   8kHz   (-12 to +12 dB)
  Pres: 16kHz  (-12 to +12 dB)

Up/Down arrows adjust selected band
Left/Right arrows select band
Bars show boost (blue) or cut (red) visually
Values applied via PipeWire filter-chain

PIPEWIRE INTEGRATION
Read channels:   pw-cli list-objects
Set volume:      pw-cli set-param <id> Props volume
Mute:            pw-cli set-param <id> Props mute
Real-time:       subscribe to PipeWire events for live VU

Or use the pipewire Rust crate for native integration.
Fallback: shell out to pactl/pw-cli if crate unavailable.

COLORS
Master channel:  #f9e2af border (yellow - special)
Sink outputs:    #89b4fa (blue)
App streams:     #cba6f7 (mauve)
Inputs/mic:      #a6e3a1 (green)
Muted:           #45475a dimmed
VU green:        #a6e3a1
VU yellow:       #f9e2af
VU red:          #f38ba8
Fader active:    #cba6f7
Selected border: #cba6f7

CLI INTERFACE
tkmix                       open TUI
tkmix list                  list all channels as plain text
tkmix vol <name> <0-100>    set volume for named channel
tkmix mute <name>           toggle mute for named channel
tkmix status                print current levels as plain text

CRATES
ratatui, crossterm, serde/serde_json, toml, anyhow,
pipewire (optional - fallback to pw-cli shell-out)

PROJECT STRUCTURE
tkmix/src/
  main.rs       CLI args, launch TUI
  app.rs        App state, event loop, refresh timer
  ui.rs         Mixer layout, faders, VU meters
  channels.rs   Channel struct, type detection
  pipewire.rs   PipeWire read/write (pw-cli or native)
  vu.rs         VU meter animation, peak tracking
  eq.rs         EQ panel rendering and control
  theme.rs      Theme loading
Cargo.toml

================================================================
TEAM 5: tkdash (Dashboard)
================================================================

BINARY: tkdash
CONFIG: ~/.config/tkdash/config.toml
DATA:   reads other tkkit app JSON files directly (no IPC)

CONCEPT
The first thing you see when you open your terminal environment.
Read-only overview of everything important right now.
Refreshes automatically. Jump to any app with one keypress.

LAYOUT
┌─────────────────────────────────────────────────────────────┐
│  Friday, June 12 2026  16:41                   tkkit v1.0   │
├──────────────────────────┬──────────────────────────────────┤
│  Today                   │  Tasks                           │
├──────────────────────────┼──────────────────────────────────┤
│  09:00  standup (30m)    │  ● fix login bug    work  HIGH   │
│  14:00  dentist (60m)    │  ● write tests      work  MED    │
│  18:00  gym              │  ● call mum         personal     │
│                          │  ● buy groceries    personal     │
│  3 events today          │  + 8 more  (12 done today)       │
│  [c] open calendar       │  [t] open tasks                  │
├──────────────────────────┼──────────────────────────────────┤
│  Notes                   │  System                          │
├──────────────────────────┼──────────────────────────────────┤
│  Today: June 12 2026     │  archbox                         │
│  > worked on tkkit...    │  CPU  ████░░░░  23%              │
│  > fixed the login bug   │  RAM  ███░░░░░  2.1/8GB          │
│  > need to write tests   │  Disk ██░░░░░░  24/128GB         │
│                          │  Up   3h 42m                     │
│  [n] open notes          │  IP   192.168.0.12               │
├──────────────────────────┴──────────────────────────────────┤
│  [r]refresh [c]cal [t]tasks [n]notes [m]mix [s]shell [q]quit│
└─────────────────────────────────────────────────────────────┘

FOUR PANELS
Today:  reads ~/.config/tkcal/events.json
Tasks:  reads ~/.config/tktasks/tasks.json
Notes:  reads ~/notes/YYYY-MM-DD.md
System: reads /proc/stat /proc/meminfo /proc/uptime + ip route

PANEL REFRESH RATES
System panel:     5 seconds
All other panels: 30 seconds
r key:            immediate full refresh

NAVIGATION
r        refresh all panels
c        switch to calendar tmux window
t        switch to tasks tmux window
n        switch to notes tmux window
m        switch to mixer tmux window
s        switch to shell tmux window
q        quit tkdash (keeps tmux session alive)
?        help overlay

TMUX INTEGRATION
If running inside tmux session named tkkit:
  c → tmux select-window -t tkkit:calendar
  t → tmux select-window -t tkkit:tasks
  n → tmux select-window -t tkkit:notes
  m → tmux select-window -t tkkit:audio
  s → tmux select-window -t tkkit:shell

If not in tmux: launch app directly in current terminal.

TODAY PANEL
- Events sorted by time
- Overdue events shown in red with !
- "No events today" empty state
- "N events remaining" counter

TASKS PANEL
- High priority first, then medium
- Max 5 shown, "+ N more" if there are more
- "12 done today" if any completed today
- Overdue tasks in red with !

NOTES PANEL
- First 5 non-empty lines after title from today's daily note
- Last modified time
- "No daily note yet - press 'n' to create one" empty state

SYSTEM PANEL
CPU:    calculated from /proc/stat
RAM:    from /proc/meminfo (used/total)
Disk:   df for home partition
Uptime: from /proc/uptime
IP:     ip route get 1

Progress bars: filled blocks for used, empty for free.
No external crates needed for system stats.

DEGRADED STATE
If a tkkit app is not installed, its panel shows:
  "tkcal not installed"
  "Run install.sh to add it"
Never crash if a data file is missing.

CRATES
ratatui, crossterm, serde/serde_json, chrono, toml, anyhow

PROJECT STRUCTURE
tkdash/src/
  main.rs         entry point
  app.rs          state, refresh timers, event loop
  ui.rs           layout and rendering
  panels/
    today.rs      tkcal data reader + renderer
    tasks.rs      tktasks data reader + renderer
    notes.rs      tknotes daily note reader + renderer
    system.rs     /proc reader + renderer
  tmux.rs         window switching
  theme.rs        theme loading
Cargo.toml

================================================================
TEAM 6: tmux config + tkstart
================================================================

FILE: ~/.config/tkkit/tmux.conf
SYMLINK: ~/.tmux.conf → ~/.config/tkkit/tmux.conf
INSTALL: deploy_configs() in install.sh handles this

PREFIX KEY
Primary:   Ctrl+Space  (ergonomic)
Secondary: Ctrl+B      (keep for muscle memory)

WINDOW SWITCHING (no prefix - direct)
Alt+1   dashboard  (tkdash)
Alt+2   notes      (tknotes)
Alt+3   calendar   (tkcal)
Alt+4   tasks      (tktasks)
Alt+5   music      (ncspot)
Alt+6   files      (yazi)
Alt+7   shell      (bash)
Alt+8   editor     (nvim)
Alt+9   audio      (tkmix)

PANE OPERATIONS (prefix required)
Prefix + |    split vertically
Prefix + -    split horizontally
Prefix + x    close pane
Prefix + h    focus left
Prefix + j    focus down
Prefix + k    focus up
Prefix + l    focus right
Prefix + H    resize left
Prefix + J    resize down
Prefix + K    resize up
Prefix + L    resize right

COPY MODE (vim)
Prefix + [    enter copy mode
v             start selection
y             yank/copy
Prefix + ]    paste

MISC
Prefix + r    reload config
Prefix + d    detach session
Prefix + $    rename session
Prefix + ?    show all keybindings

SETTINGS
mouse on
history-limit 50000
base-index 1
pane-base-index 1
renumber-windows on
automatic-rename off
escape-time 0
focus-events on
default-terminal "tmux-256color"
terminal-overrides ",*256col*:Tc"

STATUS BAR (two lines, bottom)
Line 1 - window tabs:
  [1:dashboard] [2:notes] [3:calendar] ...
  Current:  bg=#313244 fg=#cba6f7 bold
  Inactive: bg=#1e1e2e fg=#6c7086
  Activity: bg=#1e1e2e fg=#fab387

Line 2 - info bar:
  Left:   session name | hostname
  Center: Alt+[1-9] switch  |  Ctrl+Space menu
  Right:  CPU% | RAM | time

COLORS
status-bg                  #1e1e2e
status-fg                  #cdd6f4
window-status-current      bg=#313244 fg=#cba6f7 bold
window-status              bg=#1e1e2e fg=#6c7086
pane-border                fg=#45475a
pane-active-border         fg=#cba6f7
message                    bg=#313244 fg=#f9e2af
copy-mode-highlight        bg=#cba6f7 fg=#1e1e2e

BASHRC FUNCTIONS TO ADD

tkstart() {
  if [ -n "$TMUX" ]; then
    echo "Already in tmux. Use Alt+[1-9] to switch windows."
    return 1
  fi
  if tmux has-session -t tkkit 2>/dev/null; then
    tmux attach -t tkkit
    return
  fi
  echo "Starting tkkit..."
  tmux new-session -d -s tkkit -n dashboard -x 220 -y 50
  tmux send-keys -t tkkit:dashboard 'tkdash' Enter
  tmux new-window -t tkkit -n notes
  tmux send-keys -t tkkit:notes 'tknotes' Enter
  tmux new-window -t tkkit -n calendar
  tmux send-keys -t tkkit:calendar 'tkcal' Enter
  tmux new-window -t tkkit -n tasks
  tmux send-keys -t tkkit:tasks 'tktasks' Enter
  tmux new-window -t tkkit -n music
  command -v ncspot >/dev/null 2>&1 \
    && tmux send-keys -t tkkit:music 'ncspot' Enter \
    || tmux send-keys -t tkkit:music 'echo "ncspot not installed - run: install ncspot"' Enter
  tmux new-window -t tkkit -n files
  command -v yazi >/dev/null 2>&1 \
    && tmux send-keys -t tkkit:files 'yazi' Enter \
    || tmux send-keys -t tkkit:files 'echo "yazi not installed - run: install yazi"' Enter
  tmux new-window -t tkkit -n shell
  tmux new-window -t tkkit -n editor
  tmux new-window -t tkkit -n audio
  command -v tkmix >/dev/null 2>&1 \
    && tmux send-keys -t tkkit:audio 'tkmix' Enter \
    || tmux send-keys -t tkkit:audio 'echo "tkmix not installed"' Enter
  tmux select-window -t tkkit:dashboard
  tmux attach -t tkkit
}

tkstop() {
  tmux kill-session -t tkkit 2>/dev/null \
    && echo "tkkit stopped." \
    || echo "tkkit not running."
}

tklist() {
  tmux list-windows -t tkkit 2>/dev/null \
    || echo "tkkit not running. Start with: tkstart"
}

today() {
  local _b="\033[1m" _r="\033[0m" _c="\033[0;36m" _y="\033[1;33m"
  echo ""
  echo -e "${_b}$(date '+%A, %B %d %Y')${_r}"
  echo ""
  if command -v tkcal >/dev/null 2>&1; then
    echo -e "${_c}Events${_r}"
    tkcal today 2>/dev/null || echo "  No events"
  fi
  echo ""
  if command -v tktasks >/dev/null 2>&1; then
    echo -e "${_c}Tasks${_r}"
    tktasks today 2>/dev/null || echo "  No tasks"
  fi
  echo ""
  if command -v tknotes >/dev/null 2>&1; then
    echo -e "${_c}Notes${_r}"
    tknotes daily --preview 2>/dev/null || echo "  No daily note"
  fi
  echo ""
}

================================================================
REPO STRUCTURE
================================================================

tmkit-arch/
  install.sh
  README.md
  configs/
    .bashrc
    starship.toml
    newsboat/urls
    aerc/accounts.conf.example
    tmux.conf
  themes/
    theme.sh
    catppuccin-mocha.sh
    tokyo-night.sh
    nord.sh
  docs/
    arch.md
    neovim.md
    taskwarrior.md
    i3.md
    fonts.md
    wsl.md
    quickref.md
    calcurse.md
  tkcal/
    src/
    Cargo.toml
  tknotes/
    src/
    Cargo.toml
  tktasks/
    src/
    Cargo.toml
  tkmix/
    src/
    Cargo.toml
  tkdash/
    src/
    Cargo.toml

================================================================
INSTALL SCRIPT ADDITIONS NEEDED
================================================================

Add to install.sh optional_installs():

install_tkkit_apps() {
  header "tkkit apps"
  echo -e "  ${_c}Native terminal apps built for this kit.${_r}"
  echo ""

  # Check if Rust is available
  if ! command -v cargo >/dev/null 2>&1; then
    info "Installing Rust (needed to build tkkit apps)..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
      >/dev/null 2>&1 && ok "Rust installed" || warn "Rust install failed"
    source "$HOME/.cargo/env" 2>/dev/null
  fi

  local script_dir
  script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

  for app in tkcal tknotes tktasks tkmix tkdash; do
    if [ -d "$script_dir/$app" ]; then
      ask "Build and install $app? [y/N]"
      read -r choice
      if [[ "$choice" =~ ^[Yy]$ ]]; then
        info "Building $app..."
        (cd "$script_dir/$app" && cargo build --release >/dev/null 2>&1) \
          && $PRIV cp "$script_dir/$app/target/release/$app" /usr/local/bin/ \
          && ok "$app installed" \
          || warn "$app build failed"
      fi
    fi
  done
}

Also add tmux to core tools:
  install_pkg tmux "tmux (terminal multiplexer)"

And deploy tmux config in deploy_configs():
  if [ -f "$script_dir/configs/tmux.conf" ]; then
    cp "$script_dir/configs/tmux.conf" "$HOME/.config/tkkit/tmux.conf"
    ln -sf "$HOME/.config/tkkit/tmux.conf" "$HOME/.tmux.conf"
    ok "tmux config deployed"
  fi

================================================================
END OF SPEC
================================================================