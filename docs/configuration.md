# Configuration reference

`modular-resource-viewer` is configured by one JSON file. It reads the file
once at startup, runs each module's command on a cycle, and draws the results
on a grid. There is no config hot-reload: restart the program after editing the
file or the theme.

- CLI: `modular-resource-viewer [config.json]`
- If no path is given, the program tries, in order:
  1. `$XDG_CONFIG_HOME/modular-resource-viewer/config.json`
  2. `$HOME/.config/modular-resource-viewer/config.json`
  3. Each `$XDG_CONFIG_DIRS` entry (default `/etc/xdg`) +
     `modular-resource-viewer/config.json`
  4. `/usr/share/modular-resource-viewer/config.json`
  5. `./config.json`
  6. `./test.json`

A complete example using every module type is in
[`examples/full.json`](../examples/full.json). The small smoke-test config is
[`test.json`](../test.json).

If no config is found, the program does not exit. It opens a window with a
message explaining where to place a config and how to launch with an explicit
path.

## Scalar type coercion

Configuration values are deliberately forgiving:

- Numeric fields accept a JSON number or a numeric string (`2` or `"2"`).
- Boolean fields accept `true`/`false`, `1`/`0`, and the strings
  `"true"`, `"false"`, `"yes"`, `"no"`, `"on"`, `"off"`.
- Colors in theme files accept hex strings (see [Theme](#theme-file)).

Unknown fields are ignored. Unknown enum values are rejected at load time.

## Top-level fields

| Field | Type | Default | Description |
|---|---|---|---|
| `theme` | string or absent | absent | Path to a theme file, resolved relative to the config file. If absent, `theme.json` next to the config is used when present; otherwise the built-in palette is used. |
| `gridwidth` | integer | `16` | Number of grid columns. Clamped to `1..=256`. |
| `gridheight` | integer | `9` | Number of grid rows. Clamped to `1..=256`. |
| `fullscreen` | boolean | `true` | Open borderless fullscreen. |
| `monitor` | integer or absent | absent | Zero-based monitor index in the platform's `available_monitors()` order. Used for borderless fullscreen. Compositor support on Wayland is best-effort. |
| `updaterate` | number (seconds) | `2` | Delay between command batches. Clamped to `0.1..=3600`. |
| `timeout` | number (seconds) or absent | `max(updaterate, 2)` | Per-command timeout. A timed-out command is killed and rendered as an error. |
| `gap` | number (points) | `8` | Gap between grid cells. Each cell is inset by half the gap, including the outer edge. Clamped to `0..=128`. |
| `modules` | array | `[]` | Module definitions. An empty array shows “No modules configured”. |

## Common module fields

Every object in `modules` accepts these fields. `type` and `command` are the
only required ones.

| Field | Type | Default | Description |
|---|---|---|---|
| `type` | string | required | One of `speedometer`, `meter`, `graph`, `value`, `raw`, `log`, `bool`, `switch`. |
| `command` | string | required | Shell command. Run with `sh -c <command>` as the current user. |
| `title` | string or absent | absent | Heading drawn at the top of the cell. Reserves 22 points of height. |
| `returntype` | string | `"float"` | How to parse stdout: `float`, `int`, `bool`, `string`, or `exit`. See [Return types](#return-types). |
| `displaytype` | string or absent | absent | Unit/formatting hint for numeric values. It does **not** convert the value. See [Display types](#display-types). |
| `gridpos` | string `"x,y"` | `"0,0"` | Top-left cell, zero-based, origin at the top-left of the window. |
| `gridsize` | string `"w,h"` | `"1,1"` | Cell span. Width and height are clamped to the grid and to at least 1. |
| `warnlevel` | number or absent | absent | Value at or above which the module uses the theme's warning color. |
| `critlevel` | number or absent | absent | Value at or above which the module uses the theme's critical color. Takes precedence over `warnlevel`. |
| `onclick` | string or object | absent | Action when the module body is clicked. `"none"` (no action), `"run"` (run `command` now), or `{ "command": "..." }` (run a detached shell command; output ignored). The RUN button always runs `command`. |

Fields that are irrelevant to a module type are ignored (for example,
`direction` on a `value` module).

### Click behavior

Every module has a small `RUN` button in its top-right corner when the cell is
large enough. Clicking it runs that module's `command` immediately on the
worker thread and applies the result without waiting for the next `updaterate`
tick. It does not change the regular polling schedule.

`onclick` controls clicking the rest of the module body:

| `onclick` | Behavior |
|---|---|
| absent | No module-body action. The RUN button still works. |
| `"none"` | No module-body action. |
| `"run"` | Clicking the module body runs the module's `command` immediately, exactly like the RUN button. |
| `{ "command": "alacritty -e htop" }` | Clicking the module body launches the given shell command as a detached, fire-and-forget process. Its stdout/stderr are discarded, and it is not subject to the module timeout. |

Clicking the RUN button never triggers the `onclick` action. When a module has
an enabled `onclick`, hovering the body highlights its border and shows a
pointing-hand cursor. Actions run as the current user with the same trust model
as module commands.

### Return types

The command's stdout is trimmed at the end before parsing.

| `returntype` | Behavior |
|---|---|
| `float` | Parses the entire trimmed stdout as an `f64`, or the last non-empty line if the whole output is not a number. |
| `int` | Parses the entire trimmed stdout as an `i64`, or the last non-empty line if the whole output is not an integer. |
| `bool` | Accepts `true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off` (case-insensitive). |
| `string` | Uses the entire trimmed stdout, including internal newlines. |
| `exit` | Ignores stdout and uses the process exit code as an integer. A process killed by a signal yields `-1`. |

Notes:

- `raw`, `log`, and `switch` fall back to the raw text when the configured
  parser fails, so a text command can use the default `returntype` without
  producing an error. Numeric modules show a parse error instead.
- `bool` modules accept booleans from any returntype: a numeric `1`/non-zero
  value or the text `"true"`/`"false"` also works.
- For numeric values, the "last non-empty line" fallback is useful for
  commands that print a label before the number. The line still has to be a
  bare number; strip units or decorations in the command itself (for example
  with `awk` or `tr`).

### Display types

`displaytype` is a label, not a unit conversion. The command must already
return the value in the unit you want to show.

| `displaytype` | Example output for `12.34` |
|---|---|
| absent | `12.3` |
| `"percent"` or `"%"` | `12.3%` (no space) |
| `"GB"` | `12.3 GB` |
| `"°C"` | `12.3 °C` |
| `"raw"` | `12.34` (up to 3 decimals, no suffix) |

Floats use up to one decimal place by default, with trailing zeros and a
trailing `.` removed. Integers are printed unchanged. `raw` and `log` ignore
`displaytype`; their text is the command output itself.

### Grid layout

- `gridpos: "x,y"` is the column and row of the module's top-left cell.
- `gridsize: "w,h"` is the module's width and height in cells.
- The grid fills the whole window. Resizing the window rescales every cell.
- Modules are clamped into the grid. Overlapping modules are allowed; later
  entries draw on top of earlier entries.
- A module generally stretches to fill its cell. The speedometer preserves a
  roughly square shape: it uses the smaller of the cell's width and height and
  leaves the rest of the cell as module background.

## Module reference

All modules also accept the [common fields](#common-module-fields). Only
module-specific fields and behavior are listed below.

### `speedometer`

A 270° arc that fills clockwise from the bottom-left, over the top, to the
bottom-right.

| Field | Type | Default | Description |
|---|---|---|---|
| `min` | number | `0` | Lower bound of the scale. |
| `max` | number | `100` | Upper bound of the scale. Used only when `max > min`; otherwise the scale is `0..100`. |
| `warnlevel` | number | absent | Arc turns to the warning color at or above this value. |
| `critlevel` | number | absent | Arc turns to the critical color at or above this value. |

The numeric value is mapped linearly onto `min..max`. The formatted value is
drawn in the middle of the arc. If the cell is not square, the gauge is sized
to the smaller dimension and centered.

```json
{
  "type": "speedometer",
  "title": "CPU",
  "command": "top -bn 2 -d 0.01 | grep '^%Cpu' | tail -n 1 | awk '{print $2+$4+$6}'",
  "returntype": "float",
  "displaytype": "percent",
  "gridpos": "0,0",
  "gridsize": "4,4",
  "warnlevel": 80,
  "critlevel": 95
}
```

### `meter`

A horizontal or vertical bar with a directional fill.

| Field | Type | Default | Description |
|---|---|---|---|
| `direction` | string | `"right"` | Fill direction: `right`, `left`, `up`, or `down`. |
| `min` | number | `0` | Lower bound. |
| `max` | number | auto | Upper bound. If absent, `0`, or not greater than `min`, the meter auto-scales (see below). |
| `warnlevel` | number | absent | Fill turns to the warning color at or above this value. |
| `critlevel` | number | absent | Fill turns to the critical color at or above this value. |

Auto-scaling:

- If `displaytype` is `percent`/`%`, the default upper bound is `100`.
- Otherwise the upper bound is `125%` of the largest value seen so far in this
  run, with a floor of `min + 1`. This leaves a little headroom instead of
  pegging the bar at full. The bar rescales when a new maximum appears; set
  `max` explicitly for a stable scale.

The bar track is centered in the cell, with a maximum thickness of 36 points.
The formatted value is drawn on top of the bar.

```json
{
  "type": "meter",
  "title": "RAM used",
  "command": "free -m | awk '/Mem:/ {printf \"%.1f\", $3/1024}'",
  "returntype": "float",
  "displaytype": "GB",
  "min": 0,
  "max": 0,
  "direction": "right",
  "gridpos": "4,0",
  "gridsize": "6,2"
}
```

### `graph`

A time series of numeric samples, drawn as a line or as bars.

| Field | Type | Default | Description |
|---|---|---|---|
| `variant` | string | `"line"` | `line` or `bar`. |
| `history` | integer | `60` | Number of samples retained. Clamped to `2..=10000`. One sample is added per poll. |
| `min` | number | auto | Lower bound. Used together with `max`. |
| `max` | number | auto | Upper bound. Used only when `max > min`; otherwise bounds are derived from the data. |
| `warnlevel` | number | absent | Bars at or above this value use the warning color. |
| `critlevel` | number | absent | Bars at or above this value use the critical color. |

Behavior:

- If no explicit `min`/`max` range is given and `displaytype` is
  `percent`/`%`, the graph uses `0..100`.
- Otherwise the graph auto-scales to the smallest/largest observed values with
  5% padding. Bounds expand as new extremes arrive.
- The line is colored by the latest value's warning/critical level. Bars are
  colored individually.
- The latest formatted value is shown in the top-right corner. If the latest
  command failed, a short error is shown there instead and the retained
  history remains visible.
- A baseline is drawn at the bottom of the cell.

```json
{
  "type": "graph",
  "title": "Load average",
  "command": "cut -d' ' -f1 /proc/loadavg",
  "returntype": "float",
  "displaytype": "raw",
  "variant": "line",
  "history": 60,
  "gridpos": "4,2",
  "gridsize": "6,2"
}
```

### `value`

A large, centered, prettified value.

| Field | Type | Default | Description |
|---|---|---|---|
| `displaytype` | string | absent | Unit suffix/formatting hint. |
| `warnlevel` | number | absent | Text turns to the warning color at or above this value. |
| `critlevel` | number | absent | Text turns to the critical color at or above this value. |

The text is scaled down until it fits the cell (minimum 9 points). Numeric
values use the `warnlevel`/`critlevel` colors; text values use the theme's text
color. If a text value is empty and the command failed, stderr (or the exit
code) is shown as an error instead of an empty cell.

```json
{
  "type": "value",
  "title": "Uptime",
  "command": "awk '{printf \"%d days, %d hours\", $1/86400, ($1%86400)/3600}' /proc/uptime",
  "returntype": "string",
  "displaytype": "raw",
  "gridpos": "10,0",
  "gridsize": "3,2"
}
```

### `raw`

Displays the command's stdout as-is, in a monospace font.

| Field | Type | Default | Description |
|---|---|---|---|
| — | — | — | No module-specific fields. `returntype` parsing still happens, but the raw text is what is drawn. |

- Multi-line output is shown from the top, one line per row.
- Only lines that fit in the cell are drawn; there is no wrapping or scrolling.
- If stdout is empty, stderr is shown instead (useful for failing commands).
- `displaytype` is ignored for the drawn text.

```json
{
  "type": "raw",
  "title": "Kernel",
  "command": "uname -srm",
  "returntype": "string",
  "gridpos": "0,4",
  "gridsize": "4,5"
}
```

### `log`

Displays the command output like a terminal that is repeatedly re-run, keeping
only the newest lines that fit.

| Field | Type | Default | Description |
|---|---|---|---|
| — | — | — | No module-specific fields. |

- Output is rendered in a monospace font.
- Keeps the **last** lines that fit in the cell (tail behavior), so the newest
  output stays visible.
- No scrolling, no scrollback, no wrapping.
- If stdout is empty, stderr is shown instead.
- `displaytype` is ignored for the drawn text.

```json
{
  "type": "log",
  "title": "Top processes",
  "command": "ps -eo pid,comm,%cpu --sort=-%cpu | head -n 12",
  "returntype": "string",
  "gridpos": "4,4",
  "gridsize": "6,5"
}
```

### `bool`

A single green or red status circle.

| Field | Type | Default | Description |
|---|---|---|---|
| — | — | — | No module-specific fields. Uses the theme's `ok` (true) and `crit` (false) colors. |

- `returntype: "bool"` is recommended.
- A numeric `0`/non-zero value or the text `"true"`/`"false"` is also accepted.
- Parse or command errors are shown as text instead of a circle.

```json
{
  "type": "bool",
  "title": "Internet",
  "command": "ping -c1 -W1 1.1.1.1 >/dev/null 2>&1 && echo true || echo false",
  "returntype": "bool",
  "gridpos": "13,0",
  "gridsize": "3,2"
}
```

### `switch`

Maps specific command results to a background color and overlay text.

| Field | Type | Default | Description |
|---|---|---|---|
| `states` | array | `[]` | List of mappings. Each entry has `match`, `color`, and optional `text`. |
| `states[].match` | string, number, boolean, or null | required | Value to match against the command result. |
| `states[].color` | string | required | Theme role name (`background`, `surface`, `border`, `text`, `muted`, `accent`, `ok`, `warn`, `crit`) or a hex color. |
| `states[].text` | string | matched value | Text drawn over the color. |

Matching rules:

- The key is the trimmed stdout. If stdout is empty, the process exit code is
  used as the key.
- A string `match` is compared exactly after trimming.
- A numeric `match` compares against the parsed stdout number and, additionally,
  against the process exit code. This makes `returntype: "exit"` switches work.
- `true`/`false` matches compare against the text form.
- `null` matches empty output.
- If no state matches, the raw key is drawn in the muted text color.
- If the command reports an error and no state matches, the error is shown in
  the critical color.
- `returntype: "string"` or `"exit"` is the most predictable choice.

```json
{
  "type": "switch",
  "title": "System state",
  "command": "systemctl is-system-running 2>/dev/null || true",
  "returntype": "string",
  "gridpos": "10,2",
  "gridsize": "6,2",
  "states": [
    { "match": "running", "color": "ok", "text": "RUNNING" },
    { "match": "degraded", "color": "warn", "text": "DEGRADED" },
    { "match": "maintenance", "color": "crit", "text": "MAINTENANCE" }
  ]
}
```

## Theme file

A theme is a flat JSON object of color roles. It is read once at startup.

```json
{
  "background": "#1d2021",
  "surface": "#282828",
  "border": "#3c3836",
  "text": "#ebdbb2",
  "muted": "#928374",
  "accent": "#83a598",
  "ok": "#b8bb26",
  "warn": "#fabd2f",
  "crit": "#fb4934"
}
```

| Role | Used for | Aliases |
|---|---|---|
| `background` | Window background, text on light fills | `bg` |
| `surface` | Module panel background | `panel` |
| `border` | Module border and graph baseline | — |
| `text` | Primary text | `foreground`, `fg` |
| `muted` | Titles, empty states, secondary text | `dim` |
| `accent` | Normal gauge/fill/text color | — |
| `ok` | True boolean, “good” switch state | `green`, `good` |
| `warn` | Warning threshold | `yellow`, `warning` |
| `crit` | Critical threshold, false boolean, errors | `red`, `critical`, `error` |

Color formats: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa` (the `#` is optional).

### Base16 / Stylix compatibility

A theme file may instead be a base16 palette. The palette can be flat at the
top level or nested under `palette`, `colors`, or `base16`. Keys are matched
case-insensitively. Missing roles fall back to the built-in palette.

| Role | Base16 key |
|---|---|
| `background` | `base00` |
| `surface` | `base01` |
| `border` | `base02` |
| `muted` | `base03` |
| `text` | `base05` |
| `crit` | `base08` |
| `warn` | `base0A` |
| `ok` | `base0B` |
| `accent` | `base0D` |

This makes it possible to point `theme` directly at a base16 scheme file. For
Stylix, a small Home Manager module can generate the role-based file:

```nix
{ config, ... }:
let
  colors = config.lib.stylix.colors;
  theme = {
    background = "#${colors.base00}";
    surface = "#${colors.base01}";
    border = "#${colors.base02}";
    muted = "#${colors.base03}";
    text = "#${colors.base05}";
    accent = "#${colors.base0D}";
    ok = "#${colors.base0B}";
    warn = "#${colors.base0A}";
    crit = "#${colors.base08}";
  };
in
{
  xdg.configFile."modular-resource-viewer/theme.json".text =
    builtins.toJSON theme;
}
```

On Arch, Stylix is not available; use the default theme, a base16 scheme, or a
hand-written theme file. Theme changes take effect on the next launch.

## Execution model and limits

- Each module's command runs through `sh -c` with the current user's
  permissions. Configuration files are trusted input, equivalent to a shell
  script.
- A dedicated worker thread runs the modules sequentially in config order.
  The UI thread never blocks on a command.
- The first batch runs immediately at startup. After a batch finishes, the
  worker waits `updaterate` seconds before starting the next one, so the real
  period is `updaterate + command time`.
- Each command has a timeout (`timeout`, defaulting to `max(updaterate, 2)`).
  A timed-out command is killed; its module shows an error.
- Output is captured from stdout and stderr; stderr is only used for error
  messages or when stdout is empty for `raw`/`log`.
- Errors are local to a module: a failing command or unparsable value does not
  stop the other modules or the application.
- Graph history is in memory only and is lost on exit. Nothing is written to
  disk. There is no daemon, service, database, or network listener.
- Press `Escape` or close the window to exit. The polling thread stops when the
  process exits.
