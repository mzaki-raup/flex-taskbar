# FlexTaskbar

<p align="center">
  <a href="https://github.com/mzaki-raup/flex-taskbar/releases"><img src="https://img.shields.io/github/downloads/mzaki-raup/flex-taskbar/total?style=for-the-badge&color=5F4B87&labelColor=14161A" alt="Downloads"></a>
  <a href="https://github.com/mzaki-raup/flex-taskbar/releases/latest"><img src="https://img.shields.io/github/v/release/mzaki-raup/flex-taskbar?style=for-the-badge&color=5F4B87&labelColor=14161A" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/mzaki-raup/flex-taskbar?style=for-the-badge&color=5F4B87&labelColor=14161A" alt="License"></a>
  <a href="https://github.com/mzaki-raup/flex-taskbar/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/mzaki-raup/flex-taskbar/build.yml?branch=main&style=for-the-badge&color=5F4B87&labelColor=14161A" alt="Build"></a>
  <a href="https://github.com/mzaki-raup/flex-taskbar/stargazers"><img src="https://img.shields.io/github/stars/mzaki-raup/flex-taskbar?style=for-the-badge&color=5F4B87&labelColor=14161A" alt="Stars"></a>
</p>

A portable application launcher for Windows 10 (version 1703 or later) and
Windows 11, for people with a lot of apps installed. You file apps into
categories nested several levels deep (as many as your screen can show,
up to 7). Your categories and pinned apps then
sit in a bar docked against an edge of the screen (by default next to the
Windows taskbar; drag it to the bottom, top, left or right), in the look of the
original FlexTaskbar. Rest the pointer on a category and a flyout pops up with
its subcategories and apps as tiles. Rest on a subcategory and its own flyout
opens beyond it, the same way, as many levels deep as your categories go.
Flyouts always open away from the bar's edge, towards the middle of the screen.
Theme (dark, light or Windows default), colours, transparency, border and
rounded corners are all adjustable. The same categories
are also available from the tray icon, a hotkey menu, and a type-to-search
window.

FlexTaskbar does **not** replace or change the Windows taskbar. By default the
bar sits next to it, on the same edge, and it can be turned off.

- Written in Rust against the native Win32 API. There's no .NET runtime, web
  engine or UI framework to install.
- One `FlexTaskbar.exe` of about 2 MB, with no installer. Settings are kept next
  to the exe.
- Restarts itself after a crash or hang.
- Fully local: no telemetry and no analytics. The only request it ever makes is
  the update check, which can be turned off (see [Privacy](#privacy)).

> **Status — please read.** This is a complete rewrite of the earlier .NET 8 / WPF
> version, which is still in the git history. It builds for Windows, its core
> logic has unit tests, and it has now been **run and exercised on Windows 11**
> (see [What has been tested](#what-has-been-tested)) as well as under Wine.
> Treat it as a release candidate: the Windows run covered the whole flow and
> found two bugs, both fixed, but it was one machine, at one screen size, with
> one set of apps. If something misbehaves, `FlexTaskbarData\crash.log` next to the exe is
> the first place to look.

## Screenshots

![Hovering a category, subcategory flyouts floating above it three levels deep, sliding between categories, launching a pinned app, All apps, dragging an icon to rearrange the bar, and changing the appearance live](screenshots/flow.gif)

**The bar**: *All* on the left, root categories (marked with an arrow badge) and pinned apps in the
centre, *Link* and settings (⚙) on the right. These are the defaults, which
match the original .NET version.

![The bar with All, category and app icons, Link and the settings gear](screenshots/strip.png)

**Any edge**: drag the bar by an empty spot to the left, right, top or bottom.
Its flyouts open towards the middle of the screen, as horizontal strips from a
top or bottom bar and vertical strips from a side bar.

![Dragging the bar to the left, right, top and back to the bottom edge, with flyouts opening away from each](screenshots/edges.gif)

| Left edge: vertical flyouts open to the right | Right edge: vertical flyouts open to the left |
|---|---|
| ![An upright bar on the left with three vertical flyout strips opening to the right](screenshots/edge-left.png) | ![An upright bar on the right with three vertical flyout strips opening to the left](screenshots/edge-right.png) |
| **Top edge: horizontal flyouts open downwards** | |
| ![A bar at the top with three flyout levels opening downwards](screenshots/edge-top.png) | |

| Hover a category: subcategories and apps as tiles | Hover a subcategory: its flyout floats above |
|---|---|
| ![Development open: Editors, Terminals and Tools subcategory tiles, two app tiles](screenshots/tiles.png) | ![Development, then Tools above it, then Debugging above that](screenshots/subcategory.png) |
| **All: every app, labelled Store app, Chrome or Edge web app** | **Light theme, rounded floating dock** |
| ![All apps list with Calculator, Calendar and Camera labelled Store app, ChatGPT and Claude labelled Chrome web app, and chrome-debug labelled npm](screenshots/all-apps.png) | ![Light theme, bar fitted to its icons with rounded corners and a gap from the screen edge, with two flyout levels open](screenshots/light-dock.png) |
| **Drag an icon to rearrange the bar** | **Arrange the bar (from Manage or right-click)** |
| ![Notepad++ being dragged to the front of the bar, the others making room](screenshots/drag.png) | ![Arrange the bar window: a Buttons card with the bar's buttons in order and move buttons beside them](screenshots/arrange.png) |
| **Appearance window** | **Flyouts with their own corners and border** |
| ![Appearance window: General, Category flyouts, Bar and Category indicator cards in two columns, with Reset to defaults and Close in the command bar](screenshots/appearance.png) | ![Flyouts with 12 px corners and a 2 px red border over a light floating dock](screenshots/flyout-style.png) |
| **Right-click: the full menu** | **All, by category, with desktop programs, package tools and the System category hidden** |
| ![Full menu with recents, categories, all apps and commands](screenshots/menu.png) | ![All apps showing 75 of 420 apps under Development, Graphics, Games and Not in a category headings, with Sort and Show buttons](screenshots/all-sorted.png) |
| **Search** | **Custom app dialog** |
| ![Search window listing apps with their category paths](screenshots/search.png) | ![New custom app dialog: a page title, an App card with name, target, arguments and start-in fields, and OK and Cancel in the command bar](screenshots/custom-app.png) |

![Manage window: a page title, cards for categories, the apps in the selected category and all apps, cards for startup and bar, app list and hotkey options, and a command bar along the bottom](screenshots/manage.png)

These are from a scripted run on Windows 11 (1920×1080, 100% scaling), using a
demo setup: programs that were already installed, filed into example
categories. The icons, the control styling, the menus, the translucency and the
shadows are Windows' own. The plain gradient behind the bar is a backdrop the
script puts up so the shots show the app rather than whatever happened to be on
the desktop.

## Features

What follows is the whole feature set, grouped. Each row of the table is a
section below.

| Area | What you get |
|---|---|
| [Organizing your apps](#organizing-your-apps) | Categories nested as deep as the screen allows, categories that fill themselves, several bar profiles, custom apps, custom icons |
| [Where the apps come from](#where-the-apps-come-from) | Every app Start knows, including Store apps and Chrome/Edge web apps, plus nine package managers — rescanned by itself when you install something |
| [Launching](#launching) | The bar, the tray menu, a hotkey menu, type-to-search, full keyboard control, jump lists and the quick actions Windows offers |
| [The bar](#the-bar) | Any screen edge, one screen or every screen, Mica or Acrylic, auto-hide, running marks, drag to rearrange |
| [Category flyouts](#category-flyouts) | Subcategory tiles at any depth, six opening animations, six shadow styles, pinned folders as stacks |
| [Appearance](#appearance) | Dark, light or Windows default; every colour, size, border and corner adjustable; whole looks saved and exported |
| [Looking after itself](#looking-after-itself) | A portable data folder, backups, crash and hang recovery, in-place updates, a diagnostics report |

### Organizing your apps

#### Nested categories

Categories can contain subcategories, plus
apps. The same app can be filed in several categories. In the tray and hotkey
menu a category is a submenu listing its subcategories, then its apps. From the
bar, a category opens as a flyout (below).

#### How deep they go

Every level of subcategories opens another flyout, so the nesting
depth follows the screen: as many levels as fit their flyouts, between 3 and 7.
With bars on several screens the smallest answer wins, so the limit holds
wherever a flyout opens.
A level counts as two rows of tiles above or below a top or bottom bar, or one
column beside a side bar. For example, a 1920×1080 screen with the bar at the
bottom allows 5 levels (a root category plus 4 levels of subcategories),
2560×1440 allows 7, and a bar on the left or right of a wide screen allows 7.
The Manage window shows the limit above the category tree and won't add or
indent a category past it. Categories already deeper (from an import, or after
switching to a smaller screen) keep working; their flyouts just overlap.

#### Smart categories

Some categories fill themselves. Make one with *Smart…* under the
category tree in the Manage window, then *New smart category*:
- **Recently installed:** apps that turned up in the last 14 days, newest
  first. You can pick 7, 14, 30 or 90 days.
- **Most used:** the 10 apps you launch (or switch to) most often. You can
  pick 5, 10, 15 or 20.
- **Package manager tools, Web apps, Store apps,** or **apps whose name
  contains** some words (the name or the file, ignoring case).

With a smart category selected, *Smart…* changes what fills it. *Apps of a
kind* ticks one or more kinds. *Whose name contains…* sets the words; it
combines with the kinds, and an empty answer clears them. *Stop filling it
by itself* turns it into an ordinary category that keeps the apps it has.

How it behaves:
- The list updates when the app list changes (a rescan, a custom app added
  or removed) and after every launch. A smart category holds at most 48 apps.
- It can't be filled by hand: adding, removing and reordering its apps are
  turned off, and nothing can be dropped on it. So nothing you filed
  yourself ever moves. A smart category has no subcategories, but it can
  sit inside an ordinary one, and it can have an icon and a hotkey like
  any category.
- New apps are noted the first time the list contains them. Apps already
  there when FlexTaskbar first looked don't count as recently installed.
  Neither does a batch of more than 10 apps appearing at once (such as
  turning on package managers' apps), since that isn't new installs.

![The Manage window: a smart category "Package manager tools" that fills itself, its Smart… menu open on Apps of a kind](screenshots/smart-categories.png)

#### Several bars

You can keep several bars ("Work", "Gaming"…). Each has its own pinned
apps and order, and can leave out some top-level categories. Use the *Bar* submenu
in the full menu (tray icon, or right-click an empty part of the bar):
- Pick a bar to switch to it (the one in use is ticked). **Ctrl+Alt+N**
  (changeable: *Next bar* on the Manage window's *Hotkeys* card) goes to
  the next one. FlexTaskbar only takes that key once there are two
  bars, so with one bar other programs keep it.
- *New empty bar…* starts with just the categories. *New bar copying
  this one…* starts as a copy of the bar in use.
- *Rename this bar…* and *Delete this bar*. The last bar can't be
  deleted. Deleting one only forgets its pins and order; the apps and
  categories stay.
- To leave a category off a bar, right-click it there and choose *Hide
  from this bar*. *Show on this bar* in the *Bar* submenu puts it back.
  A hidden category stays in the menus, in search and on the other bars.

Pinning, unpinning, dragging and *Arrange the bar* all change the bar in
use. The bar starts as *Main*.

![The Bar submenu: the bars Main and Gaming (ticked), Next bar, New empty bar…, New bar copying this one…, Rename this bar…, Delete this bar, and Show on this bar](screenshots/bars.png)

#### Custom apps

Beyond what Windows lists, you can add any program, shortcut, file, URL, `shell:` path or
protocol (such as `ms-settings:`) as an app, with optional arguments, a start
folder and "Run as administrator". Browser web apps can also be added by hand,
for example target `chrome_proxy.exe` with arguments `--profile-directory=Default --app-id=…`.
To add apps quickly, drag `.exe` or `.lnk` files onto the Manage window.

#### Custom icons

Any app or category can have a picture of its own, from PNG, ICO, SVG, JPG, BMP or GIF
files. A copy of the image is kept in the data folder, so moving or deleting the
original doesn't break the icon.

#### Importing from the old FlexTaskbar

In the Manage window, *Import old settings…* reads `%APPDATA%\FlexTaskbar\categories.json` and
`applications.json` from the .NET version. It adds those categories and apps
next to your current ones. Each imported app keeps its exact launch command, and
custom icons are copied over.

### Where the apps come from

#### All your apps, automatically

The app list is the Windows shell Apps folder
(`shell:AppsFolder`), the same list as Start's "All apps". So *All*, search and
the Manage window include:
- desktop programs;
- **Microsoft Store and other modern Windows 10/11 apps** (packaged apps, by
  their AppUserModelID, such as Calculator or Windows Terminal);
- **web apps installed from Google Chrome** (*Install app* / *Create shortcut*)
  and **from Microsoft Edge** (*Install this site as an app*), and those of
  other Chromium browsers.

Each app is labelled by kind: *Store app*, *Chrome web app*, *Edge web app*,
*Web app* or *Custom* (desktop programs have no label). The label shows on the
right in the *All* list and the Manage window, and next to the category path in
search, so typing "web app" or "store" finds them. If the Apps folder can't be
read, FlexTaskbar falls back to scanning the Start Menu shortcut folders, where
Chrome's web apps (its *Chrome Apps* folder) are still recognised; Store apps
need the Apps folder.

#### Apps from package managers

Many package managers install programs without
a Start Menu entry. FlexTaskbar also lists the programs in their folders,
labelled by manager:

| Manager | Folder it looks in |
|---|---|
| winget (portable packages) | `%LOCALAPPDATA%\Microsoft\WinGet\Links`, `%ProgramFiles%\WinGet\Links` |
| Scoop | `%SCOOP%\shims` (default `~\scoop\shims`), and the global `%ProgramData%\scoop\shims` |
| Chocolatey | `%ChocolateyInstall%\bin` (default `%ProgramData%\chocolatey\bin`) |
| npm (global packages) | `%APPDATA%\npm` |
| pip (`--user` and per-user Pythons) | every `PythonXY\Scripts` under `%APPDATA%\Python` and `%LOCALAPPDATA%\Programs\Python` |
| pipx | `%PIPX_BIN_DIR%` (default `~\.local\bin`) |
| Cargo | `%CARGO_HOME%\bin` (default `~\.cargo\bin`) |
| .NET tools | `~\.dotnet\tools` |
| Go | `%GOBIN%`, or `%GOPATH%\bin` (default `~\go\bin`) |

The managers' own commands (`choco`, `scoop`, `npm`, `pip`, `cargo`…) are left
out, and a program that is already in the list under the same name (for
example a Scoop app that also has a Start Menu shortcut) isn't listed twice.
Command-line tools open in a console window that stays open, in your user
folder. Their path is handed to `cmd.exe` quoted so that characters a file
name may contain, such as `&`, can't start another command; a path cmd would
still expand (with `%` or `!` in it) is started directly instead. Apps that winget, Chocolatey or UniGetUI install with a normal
installer have a Start Menu entry, so they are in the Apps folder anyway.
Turn this off with *Include package managers' apps* on the Manage window's *Apps and settings* card.

#### Automatic rescan

The list is rescanned in the background when FlexTaskbar
starts, on demand (*Rescan apps*), and **by itself when apps are installed or
removed**. A background thread watches the Start Menu folders (where installers,
winget, Chocolatey, UniGetUI and Chrome/Edge web apps put their shortcuts),
`%LOCALAPPDATA%\Packages` (every Store app gets a folder there) and the package
managers' folders above. A few seconds after the last change, once the
installer has finished, the list is rescanned, so a new app or web app appears
in *All*, search and the Manage window without doing anything, and one you
uninstalled or deleted leaves them. That includes a Start Menu shortcut its
uninstaller left behind, which Windows' own list still shows: an entry whose
program is no longer on a drive that is there is dropped (one on an unplugged
drive or a network share stays). Custom apps work the same way: one whose
program, folder or Store app is gone is left out of *All*, search and the smart
categories. It is kept, so it comes back with its categories and settings if
you reinstall the program in the same place. In the Manage window's *All apps*
list it reads *(program not found)*, so you can delete it there. Folders that
appear later (a package manager installed after FlexTaskbar started) are
picked up within a few minutes. Turn it off with *Rescan when apps are
installed or removed* on the Manage window's *Apps and settings* card.

The last scan is cached in the data folder (`apps-cache.json`), so the bar is
ready as soon as it starts rather than waiting for a scan to finish.

### Launching

#### Five ways to launch

| How | What you get |
|---|---|
| The bar | Hover a category, click a pinned app, or click *All*; right-click for the full menu |
| Left- or right-click the tray icon | The full menu |
| **Ctrl+Alt+M** (changeable) | The category menu at the mouse pointer |
| **Ctrl+Alt+Space** (changeable) | The search window: type, use ↑/↓ to pick, Enter to launch, Esc to close |
| **Ctrl+Alt+B** (changeable) | The bar's *All* list, ready for the keyboard (see below) |
| **Ctrl+Alt+N** (changeable) | The next bar, if you have made several (see *Several bars*) |
| **A category's own hotkey** (none until you set one) | That category's flyout, ready for the keyboard; for a subcategory (no button on the bar), its menu at the pointer |

Every hotkey is set on the Manage window's *Hotkeys* card; Backspace in a box
turns one off. FlexTaskbar says so rather than failing silently if another
program already holds the key.

#### Search

Search matches the app name, its file name, and the names of the categories it
is filed under. So typing "dev" finds every app inside "Dev › Editors" too.
Initials work as well ("vsc" → Visual Studio Code). When the box is empty, it
lists recently used apps first, then everything else A–Z.

The list is virtual, so it holds only the rows on screen however many apps are
installed.

#### Running apps

An app with a window open gets a mark: a short line under
its icon on the bar (*Line*, like Windows 11) or a dot (*Dot*, like macOS),
under its tile in a flyout, and on the left of its row in *All*. Change or
turn it off with *Running apps* on the Appearance window's *Bar* card.
Clicking a running app **switches to it** instead of starting another
copy: it comes to the front (restored if minimised); if it is already in
front, its only window is minimised, or with several the next one comes
forward, like the Windows taskbar. **Shift+click** starts another copy.
Turn switching off with *Clicking a running app switches to it* on the
Manage window's *Startup and bar* card.

Windows are matched to apps by their AppUserModelID (Store apps, Chrome and
Edge web apps) or by the program they run, which the app list reads from
each Start Menu shortcut. A web app's window counts only for that web app,
not for the browser. A **custom app** is matched by what you gave as its
target: `shell:AppsFolder\<id>` by that id (so a Store or web app pinned
from the app list is recognised), `chrome.exe --app-id=<id>` by the
`Chrome._crx_<id>` window Chrome opens for it, and anything else by its
program. A few of Windows' own apps are listed under an id their windows don't
carry at all — File Explorer is `Microsoft.Windows.Explorer` in the app
list, but its windows are plain `explorer.exe` windows — and are matched by
their program instead. Windows tells FlexTaskbar when windows open and close
(it registers for the same notifications the taskbar gets), so the marks
follow without any polling.

![Notepad++ and Calculator open: a line under each bar icon (like Windows 11), or a dot (like macOS)](screenshots/running-marks.png)

#### Recent files and quick actions

An app's right-click menu — on the bar, and on a tile or row in any flyout —
holds two more things:
- the files the app was last used on — its **Windows jump list**, the same
  list the taskbar shows — at most ten, newest first. Click one to open it.
  Long names are shortened in the middle so the kind of file still shows.
- ***Run***, when the app already has a window open — a click switches to
  that window rather than starting anything, so this is how to ask for
  another copy without holding Shift. It sits directly above *Run as
  administrator*, and isn't there at all when the app isn't running. Whether
  a second copy actually appears is the app's own business: a desktop
  program like PuTTY opens another window, while a Store app such as Notepad
  brings its existing one forward instead.
- ***Open file location***, ***Run as administrator*** and ***Uninstall***.

Neither part is guessed. The files come from the app's own jump list
(`IApplicationDocumentLists`), and the actions are whatever **Windows itself
offers** for that app, asked for by canonical verb and carried out through
the shell — so a Store app, which has no file on disk, shows no *Open file
location*, and *Settings*, which can't be removed, shows no *Uninstall*. An
app with neither files nor actions adds nothing to its menu. Apps found only
as a file on disk (the Start Menu fallback, and apps added with *Link*) have
no jump list of their own, so they show only the actions.

Carrying an action out happens on a background thread, so an uninstaller or
a UAC prompt never holds up the bar. Launching works the same way, so a slow
shell handler can't freeze the bar either.

#### Folders on the bar

A folder can go on the bar too. Drag one onto it (or use *Link* with a
folder as the target) and it opens like a category: rest on it, or
click it, and a flyout lists what is in it, like the Dock's stacks.
Subfolders come first and open their own flyout beyond (as deep as
categories may go); files open as they would in Explorer; *Open folder*
at the end opens it in Explorer. Hidden and system files are left out,
and at most 48 things are shown (*Open folder* says how many more there
are). The folder is read when its flyout opens, so it is always up to
date; nothing watches it in between. Folders work with the keyboard and
Tab like categories.

A folder on a network share that doesn't answer within 1.5 seconds (an
offline server) opens as just *Open folder* with "This folder isn't
responding", instead of freezing the bar. Files on a share show their
first letter rather than their icon, since asking Windows for each icon
there can be slow.

![A pinned folder's flyout (Docs, Pictures, files and Open folder), with Docs open above it](screenshots/folder-stack.png)

### The bar

The bar is docked against a screen edge, laid out like the original
FlexTaskbar: *All* at the start, the root categories and pinned apps in the
centre, *Link* and ⚙ at the end.

#### Which screens

By default there is one bar, on the main screen. *Screens*
in the Appearance window changes that:
- *Main screen only* (the default);
- *Every screen* — a bar on each, every one docked and reserving space on its
  own monitor, with its own icons at that monitor's DPI;
- or one named screen (*Screen 2 — 2560 × 1440*, and so on), listing the
  monitors attached at the moment the window opened.

All the bars look the same and show the same categories and pinned apps:
there is one set of settings, not one per screen. Only one bar's flyouts are
open at a time — the bar you are pointing at, or on the screen the pointer
is on when you press a hotkey. Dragging one bar to another edge moves them
all, since *Position* is one setting.

Attaching or detaching a monitor adds or removes its bar by itself, and the
other bars are left alone (they keep their icons and don't flicker). A chosen
screen that is detached falls back to the main screen, so you are never left
without a bar; attach it again and the bar goes back to it. Windows reuses
display names (`\\.\DISPLAY2`), so a *different* monitor plugged into the
same slot inherits the choice.

#### Any edge

By default it sits next to the Windows taskbar, on the same
edge. To move it, press on an empty spot of the bar and drag it towards
another edge of the screen: it docks there as soon as the pointer is nearest
that edge, like the Windows taskbar. Or pick *Position* in the Appearance
window (*Next to the Windows taskbar*, *Bottom*, *Top*, *Left*, *Right*).
On the left or right edge the bar stands upright: *All* at the top, icons
down the middle, *Link* and ⚙ at the bottom.

#### The start of the bar: *All*

*All* sits at the left of a bottom or top bar, and at the top of a side bar.
Click it for a list of every app (scroll with the wheel;
right-click an app to pin or unpin it). A row too narrow for a long name
ends in an ellipsis and shows the full name as a tooltip.
- **Sort:** the *Sort* button at the top orders the list by name (A–Z or
  Z–A), by type (desktop programs, Store apps, web apps, package managers'
  apps, custom apps), by category (a heading per root category, an app filed
  under two shows under both, then *Not in a category*), or with recently
  used apps first.
- **Show:** the *Show* button ticks app types and root categories on and
  off. Hiding a category hides the apps that are only in that category;
  *Not in a category* covers the rest, and *Show everything* turns it all
  back on. While anything is hidden the title reads e.g. "12 of 15 apps".
- Both choices are saved (`settings.all_apps`).
- **Your own picture instead of the word "All".** In the Appearance window,
  *All button picture* → *Choose…* takes any PNG, JPEG, BMP, GIF, ICO or
  SVG file. A copy is kept in the data folder (`FlexTaskbarData\icons\`), so it
  travels with the portable settings and the original can be moved or
  deleted. *Use text* goes back to the word (and deletes the copy), as does
  *Reset to defaults*.

  ![The bar with a four-squares picture on the All button](screenshots/all-icon.png)

#### The centre of the bar: categories and pinned apps

A category carries a
bright badge in the accent colour on its icon's corner, with an arrow pointing
where its flyout opens (up from a bottom bar, down from a top bar, sideways
from a side bar). That mark can be changed in the Appearance window
(*Category indicator*): a badge with an arrow, a plain arrow, a dot, a folded
corner, an underline, none at all, or **your own picture**. Pick *Your own
picture* (or *Choose…*) and select any PNG, JPEG, BMP, GIF, ICO or SVG file;
a copy is kept in the data folder (`FlexTaskbarData\icons\`), so the original can be
moved or deleted. *Remove* deletes the copy. The mark's size is adjustable
too.

![The seven indicator styles on the bar's category icons](screenshots/indicators.png)

**Pinned apps** launch with a click. You can pin an app from the Manage
window (*Pin to strip*), from the *All* list, with *Link*, by dragging
`.exe`/`.lnk` files onto the bar, or by dragging it out of a flyout.

#### The end of the bar: *Link* and ⚙

These sit at the right of a bottom or top bar, and at the bottom of a side
bar. *Link* adds a website, program, file or `shell:`
path and pins it to the bar. ⚙ **opens the Manage window, and closes it
again** if it is already open — the same thing its *Close* button does, so
the gear puts it away without going to the window to do it. Only the gear
works that way: the tray menu, the bar's context menu and `--manage` all
mean "show it", and closing one that was already up would be a surprise.

#### Hover animations

Every icon of the bar (categories and pinned apps) can answer the pointer, in
the spirit of the macOS Dock. Pick one in the Appearance window, or turn
them off:
- *Magnify* (the default): the icon under the pointer grows, its neighbours a
  little, following the pointer smoothly;
- *Lift*: the icon rises towards the screen;
- *Bounce*: the icon hops twice;
- *Pulse*: the icon briefly grows and settles;
- *Off*.

The icons grow and move within the bar's thickness (a thicker bar leaves more
room). Frames are drawn only while something moves, about 60 a second, and
stop as soon as it settles.

![Magnify, Lift, Bounce and Pulse as the pointer sweeps along the bar](screenshots/hover-animations.gif)

#### Rearranging

- **Rearrange by dragging.** Press on a category or app icon and drag it along
  the bar; the others make room, and it stays where you let go. Categories
  and apps can be mixed in any order. Let go away from the bar to cancel.
- **Arrange the bar** (in the Manage window, the menu, or right-click the bar): the same
  order as a list, left to right. Drag a row, or use *Move to start*, *Move
  left*, *Move right*, *Move to end* and *Unpin*. Changes show on the bar
  straight away. (This order is the bar's own; the menus keep the order of
  the category tree.)
- **Right-click** an icon to move it left or right, unpin it (an app) or hide
  it from this bar (a category), arrange the bar, manage categories or change
  the appearance; right-click anywhere else for the full menu.

#### Dragging apps out of a flyout or the *All* list

Press on a tile or a row
and drag: a see-through copy of its icon follows the pointer.
- Let go **between two buttons on the bar** (a line shows where) and the
  app is pinned there. If it is pinned already, it moves there.
- Let go **on a category's button** (it gets a ring) and the app is filed
  in that category. The same works on a **subcategory's tile** in an open
  flyout.
- Let go **between two tiles of a category flyout** (a caret in the accent
  colour shows where) and the app moves there: that is how the tiles of a
  flyout are **rearranged**. Dropped in another category's flyout it joins
  that category in that place. Smart categories fill themselves, so their
  tiles can't be rearranged, and the *All* list and folders keep their own
  order. The flyouts stay open, so several tiles can be moved in a row.
- The app stays wherever else it was filed; an app can be in several
  categories.
- Letting go anywhere else, or pressing Esc, cancels.

![Registry Editor dragged out of the Development flyout, a line on the bar where it would be pinned](screenshots/drag-from-flyout.png)

#### Screen space, full-screen apps and auto-hide

- **Screen space.** By default the bar reserves its space like the taskbar
  does, so maximized windows stop above it. You can turn that off in the Manage
  window, and then the bar floats on top instead.
- **Full-screen apps.** A bar takes itself off the screen while a full-screen
  app — a game, or a video player — is in front on *its* monitor, whatever
  *Auto-hide* is set to, and comes back the moment that window goes, is
  closed, or loses the focus. With a bar on each screen only the one the
  full-screen window covers goes; the others stay where they are.

  Which window counts is decided by FlexTaskbar, not taken from the shell.
  Windows tells app bars when "a full-screen app" appears, but on **Windows
  10** it counts any window that reaches every edge of a monitor — an
  ordinary maximized one included, which is what happens as soon as nothing
  reserves space on that edge (*Reserve space* turned off, an auto-hiding
  bar, or a Windows taskbar set to hide itself) — it sends the same word to
  every bar on every screen, and the matching "it has gone" goes missing
  often enough (a game that exits while another window has the focus) to
  leave a bar hidden for good. Taken at face value, all three cost people
  their bar — a bar with *Auto-hide* set to *Never* disappearing behind a
  maximized window and staying away — so it isn't. The window in front is
  measured against each bar's own monitor and has to have dropped its frame
  — a caption or a sizing border means maximized, not full screen — and the
  check runs again
  on every window change and once a second while a bar is hidden, so nothing
  the shell forgets to say can cost you your bar for longer than that.
- **Auto-hide.** *Auto-hide* on the Appearance window's *Bar* card hides the
  bar when the pointer leaves it: *Slide away* slides it past the screen
  edge, *Fade away* fades it out. A 2-pixel line stays at the edge; touch
  it with the pointer and the bar comes back. *Hide after* sets the delay
  (0–3000 ms, 600 by default). The bar stays while one of its flyouts or
  its menu is open or an icon is being dragged, and comes back by itself
  for the bar hotkey. An auto-hiding bar doesn't reserve screen space and
  docks against the screen's own edge, so when shown it lies over the
  Windows taskbar rather than above it. The exception is a Windows taskbar on
  the same edge that is set to hide itself too. Then the bar keeps clear of the
  screen edge, so it can't take the pointer away from the taskbar. When
  Windows brings its taskbar up, the bar appears just above it, and it goes
  again once the taskbar has gone and the pointer has left the bar. It works
  per screen, with each bar following the taskbar on its own screen, on both
  Windows 10, which slides its taskbar off the edge, and Windows 11, which
  leaves it in place and makes it invisible. The bar starts its *Hide after*
  delay once the Windows taskbar has hidden, so with the default 600 ms it
  goes about half a second later; set *Hide after* to 0 (or up to about 100)
  to have both disappear together. There is
  nothing to set up; the bar hotkey still shows the bar on its own. Each frame
  of the slide or fade
  moves or fades the last drawing of the bar; nothing is redrawn. *Never*
  means the bar never hides itself: the only thing that still takes it off
  the screen is a genuine full-screen app on its monitor, as above.

#### Turning the bar off

*Show icon strip* in the full menu is a tick: turn it off and the bar goes
away, while the tray icon, the hotkeys, search and the menus all keep
working — FlexTaskbar becomes a keyboard launcher with no bar. Windows gets
the reserved screen space back at once. Turn it on again from the same
menu, or from *Show icon strip* on the Manage window's *Startup and bar* card.

#### The full menu

Right-click an empty part of the bar, or click the tray icon:

| Entry | What it does |
|---|---|
| *Recent* | The apps you launched last (`max_recents`, 10 by default; `show_recents_in_menu` hides the submenu) |
| Each root category | A submenu of its subcategories, then its apps, at any depth |
| *All apps* | Every app; split into A–Z submenus above `group_all_apps_above` (40 by default) |
| *Search…* | The search window (shows its hotkey) |
| *Manage categories…* | The Manage window |
| *Arrange the bar…* | The order of the bar's buttons as a list |
| *Bar: …* | The bar profiles — switch, create, copy, rename, delete, and *Show on this bar* (see *Several bars*) |
| *Appearance…* | The Appearance window |
| *Rescan apps* | Scan the app list now (greyed, and reads *Scanning apps…*, while one is running) |
| *Show icon strip* | A tick: the bar itself on or off |
| *Start with Windows* | A tick: the per-user Run entry (see *Portable data*) |
| *Diagnostics…* | What FlexTaskbar is costing right now (see *Performance*) |
| *Open data folder* | The data folder, in Eden Explorer if it is installed, otherwise Explorer |
| *Check for updates… (v…)* | Ask the forge now; the running version is on the entry (see *Updating*) |
| *Exit* | Close FlexTaskbar; the supervisor does not restart it |

### Category flyouts

Resting the pointer on a category opens a flyout beside
it, on the screen side: above a bottom bar, below a top bar, to the right of
a left bar and to the left of a right bar.

#### Tiles at any depth

The flyout holds:
- its **subcategories and apps as tiles**, each a large icon with the name
  underneath, wrapped over **two lines** and ending in an ellipsis when it
  is longer than that (a long name never spills past its tile). Resting the
  pointer on a tile shows the **full name as a tooltip**, as on the bar.
  Subcategories come first and carry the same arrow badge, like
  categories on the bar. The flyout runs the same way as the bar: on a top
  or bottom bar it is a **horizontal strip** (4 tiles per row by default,
  wrapping into more rows); on a left or right bar it is a **vertical
  strip**, one column top to bottom, wrapping into another column only if
  it would be taller than the screen;
- resting the pointer on a subcategory opens **its flyout beyond this one**
  (further from the bar, lined up with the tile), and so on down the levels.
  Moving to another subcategory switches it; resting on an app tile closes
  it. Tiles fill from the bar's side outwards: below a top bar the **app
  icons fill the top rows first**, right under the bar, and the
  subcategories follow below them, nearest where their own flyouts open;
- *No apps in this category* when it's empty. Flyouts only launch apps;
  categories are managed in the Manage window (⚙ on the bar, or
  right-click a category and pick *Manage categories…*).
- The flyouts close shortly after the pointer leaves all of them and the
  bar button.
- **Slide between categories.** While a flyout is open, moving along the bar
  switches to the next category straight away.

#### Keyboard control

Click *All*, or press the bar hotkey
(**Ctrl+Alt+B**, changeable on the Manage window's *Hotkeys* card, or
run `FlexTaskbar.exe --bar`), and the flyouts take the keyboard:
- **arrow keys** move between tiles and rows (a ring in the accent
  colour shows where you are), scrolling the *All* list at its ends;
  **Page Up/Down**, **Home** and **End** scroll it further;
- **typing** jumps to the first app or tile whose name, or a word in
  it, starts with what you typed (pause a second to start again;
  typing the same letter again moves to the next one). In *All* it
  searches the whole list, not just what's on screen;
- **Enter** (or **Space**) launches, or opens a subcategory and moves
  into it; **Esc** or **Backspace** goes back a level, and closes from
  the first;
- **Tab** / **Shift+Tab** move to the next or previous button on the
  bar with a flyout (*All*, then each category).

Once a key has been used the flyouts stay open while the pointer is
elsewhere, and close when you switch to another window; until then
they close when the pointer leaves, as before.

![The All list with the keyboard focus ring on Notepad after typing "note"](screenshots/keyboard.png)

#### Opening animation

Every flyout (category, subcategory and *All*)
can animate as it opens. Pick one in the Appearance window
(*Opening animation*), with its length (60–600 ms, 180 by default):
- *Fade* (the default): fades in;
- *Slide*: fades in, moving out a little from the bar;
- *Scale*: grows out of the button it opens from;
- *Drawer*: pulled out of the bar, the far end first;
- *Genie*: stretched out of its button like the macOS genie effect, the
  far end widening first and the end at the bar staying as narrow as the
  button until last;
- *Off*: shown at once.

**Closing** plays the same animation in reverse (a little quicker),
back into the button: a Genie flyout is pulled back in, a Drawer one
slides back into the bar. Turn it off with *When closing* → *Close at
once*. A closing flyout no longer takes the pointer, so the next one
opens straight away; moving along the bar to another category swaps
them at once.

Each frame is made from the finished flyout, so it is drawn only once;
the frames run only while it opens, and the flyout can be used straight
away.

![A category flyout opening with the Genie animation (slowed to 600 ms)](screenshots/flyout-genie.gif)

#### Shadow

Every flyout (category, subcategory and *All*) casts a
shadow on the desktop. Pick its style in the Appearance window
(*Shadow*), and how strong it is (*Shadow strength*, 10–100 %):
- *Soft* (the default): soft and a little below, like Windows 11's menus;
- *Floating*: larger and further below, lifted off the desktop;
- *Even all round*: the same on every side;
- *Sharp*: a crisp shadow offset to the lower right;
- *Glow*: a halo in the accent colour;
- *Off*.

The shadow stops at the bar's edge so it never dims the bar's icons, and
the pointer passes through it: resting on a shadow is the same as
leaving the flyout, and clicks there reach what's underneath. It is
drawn once per flyout size and look, and reused while the flyout is
redrawn on hover or scrolled, so it adds nothing to hovering.

![The six shadow styles on a category flyout: Off, Soft, Floating, Even, Sharp and Glow](screenshots/flyout-shadows.png)

### Appearance

Right-click the bar (or use the menu) and pick *Appearance…*.
Every change shows on the bar straight away:

| Setting | Choices | Default |
|---|---|---|
| **General** | | |
| Theme | Windows default, Dark, Light | Dark (the original look) |
| Accent colour | Any colour (marks the open button) | Light blue `#60CDFF` |
| Background colour | Any colour; the text turns dark or light to stay readable | Theme's colour |
| Background opacity | 10–100 % (icons and text stay solid) | 87 % |
| Icon size | 16–48 | 32 |
| **Category indicator** | | |
| Style | Badge with arrow, Arrow, Dot, Folded corner, Underline, Your own picture, None | Badge with arrow |
| Picture | Any PNG, JPEG, BMP, GIF, ICO or SVG; copied into `FlexTaskbarData\icons\` | none |
| Size | 25–80 % of the icon | 48 % |
| **Bar** | | |
| Screens | Main screen only, Every screen, or one named screen | Main screen only |
| Backdrop (Windows 11) | Off (plain translucency), Mica, Acrylic, Mica Alt | Off |
| Position | Next to the Windows taskbar, Bottom, Top, Left, Right (or drag the bar) | Next to the Windows taskbar |
| Bar width | Full screen width, or fitted to its icons (a floating dock) | Full |
| Auto-hide | Never, Slide away, Fade away | Never |
| Hide after | 0–3000 ms | 600 ms |
| Border colour | Any colour | A faint line in the text colour |
| Border width | 0–6 | 1 |
| Corner radius | 0–24 (0 = square, like the taskbar) | 0 |
| Gap from screen edge | 0–24 | 0 (docked flush) |
| Bar thickness | 32–96 (its height, or its width on a side edge) | 48 |
| Hover animation | Off, Magnify (like the macOS Dock), Lift, Bounce, Pulse | Magnify |
| Running apps | No mark, Dot (like macOS), Line (like Windows 11) | Line |
| All button picture | Any PNG, JPEG, BMP, GIF, ICO or SVG instead of the word; copied into `FlexTaskbarData\icons\`; *Use text* goes back | The word "All" |
| **Category flyouts** | | |
| App tiles per row | 1–12 (top and bottom bars; on a side bar a flyout is one column) | 4 |
| Border colour | Any colour | Same as the bar |
| Border width | 0–6 | 1 |
| Corner radius | 0–24 | 6 |
| Opening animation | Off, Fade, Slide, Scale, Drawer, Genie (like macOS) | Fade |
| Animation length | 60–600 ms | 180 ms |
| When closing | Play it in reverse, Close at once | Play it in reverse |
| Shadow | Off, Soft (like Windows 11), Floating, Even all round, Sharp, Glow (accent colour) | Soft |
| Shadow strength | 10–100 % | 100 % |

The theme also applies to the menus, the search window and the settings
windows. *Reset to defaults*
brings back the original look.

#### Mica or Acrylic behind the bar

(Windows 11 22H2 and later.) *Backdrop*
in the Appearance window swaps the bar's plain translucency for one of
Windows 11's own blurred backdrops: *Mica* (the wallpaper, heavily blurred),
*Acrylic* (what is behind the bar, blurred and tinted), or *Mica Alt* (more
of the wallpaper's colour). *Off* is the default and changes nothing.

A backdrop is drawn by Windows behind the whole window, which a layered
window can't have — so with one chosen the bar is built as an ordinary
window and painted into instead. That settles a few things, and the
Appearance window simply behaves accordingly while a backdrop is on:
- the bar's **own background goes**, because the backdrop *is* the
  background; icons, text, the border and the hover and pressed highlights
  are drawn over it as before;
- the **floating margin and *Fit to icons*** don't apply: Windows fills the
  whole window with the backdrop, so a margin would be a blurred band around
  the bar. The bar sits flush and takes the full width;
- **auto-hide slides** rather than fades, since fading needs the layered
  window a backdrop can't be;
- the **corners are Windows' own**, rounded to match *Corner radius*.

The **flyouts keep their plain translucency**: their opening animations
(Genie, Drawer, Fade…) need a layered window, and a backdrop would cost
them. On Windows 10, and Windows 11 before 22H2, there is no such backdrop
and the setting is greyed out.

#### Saved looks

*Saved looks…* in the Appearance window keeps whole looks
to switch between:
- *Save this look…* stores everything on the page under a name (saving
  under a name that exists asks before replacing it);
- *Use "…"* switches to a saved look in one click; *Delete* removes one;
- *Export this look…* writes it, with its pictures (indicator and *All*
  button), to a `.flexlook` file to share or keep; *Import a look…* adds
  one and switches to it. Import is checked like a backup (see *Portable
  data*): only `look.json` and plain picture names, sizes and checksums.
  A picture that clashes with a different one of the same name is kept
  under a new name, and an imported look whose name is taken gets
  "(2)" added.

Pictures a saved look shows are kept even when the current look stops
using them.

#### The settings windows

The Manage, Appearance, *Arrange the bar* and custom-app
windows share one look, in the style of Windows 11 Settings: a page title
with a line on what the page does, the settings grouped on white cards with
rounded corners and a title each (*Categories*, *All apps*, *Startup and
bar*, *Hotkeys*, *General*, *Category flyouts*…), on a soft grey page, and a
command bar along the bottom for the window's main buttons. The cards are
drawn anti-aliased, only when Windows asks for the window to be painted.
They follow the *Theme* setting like the bar does: **dark** (the default)
or light, switching straight away when the theme changes, including the
title bars, lists, text boxes and drop-downs.

The Manage window is destroyed when you close it, so it costs nothing while
you are not using it.

![The Manage window in the dark theme: dark cards on a darker page](screenshots/manage-dark.png)

### Looking after itself

Each of these has a section of its own below:

| | |
|---|---|
| [Portable data](#portable-data) | Everything in a `FlexTaskbarData` folder beside the exe, written atomically with a last-known-good copy; *Back up settings…* and *Restore…* as one checked `.zip` |
| [Crash and hang recovery](#crash-and-hang-recovery) | A supervisor process restarts the launcher if it dies or stops responding, and gives up rather than looping |
| [Updating](#updating) | Checks once a day, shows the release notes, and replaces itself only when the download's SHA-256 matches the published checksums |
| [Command-line options](#command-line-options) | `--search`, `--menu`, `--bar`, `--manage`, `--diagnostics`, `--exit`, `--reset` drive the running copy from a hotkey tool |
| [Accessibility](#accessibility) | Screen readers through MSAA, a visible focus ring, Windows high contrast, and *Animation effects* off meaning nothing moves |
| [Performance](#performance) | *Diagnostics…* reports memory, CPU, GDI/USER objects, handles, drawing times, and whether this copy started at logon |
| [Privacy](#privacy) and [Security](#security) | What leaves the machine (only the update check), and how launching, pictures, names and restores are kept safe |

The exe identifies itself to Windows: *FlexTaskbar*, its version and
*Procybro Solutions* show in Explorer's **Details** tab, in Task Manager and
on the UAC prompt.

## What changed from the .NET version

The docked bar is back in its original look: *All* on the left, category and
app icons in the centre, *Link* and ⚙ on the right, and category flyouts with
subcategory and app tiles. Managing categories moved out of the flyouts into
the Manage window. Subcategory flyouts open beyond the one they come from,
like the bar's own categories, and the bar can sit on any edge of the screen. Its colours, transparency,
border and corners are now adjustable.
It now sits beside the Windows taskbar instead of trying to replace it, so these
old taskbar features are gone on purpose:
- running-window buttons
- the tray-icon mirror
- the clock and status indicators

Everything about organising and launching apps carried over:
- categories, now nested up to 7 levels deep
- pinned apps
- custom category and app icons
- custom and web apps
- search
- recents
- hotkeys
- reserving screen space
- crash recovery

Your old categories can be imported (see above).

## Getting started

1. Put `FlexTaskbar.exe` in any folder you can write to, for example
   `D:\Tools\FlexTaskbar\` or a USB stick, and run it. The exe isn't code-signed,
   so Windows SmartScreen may ask you to confirm the first time.
2. On first run the **Manage categories** window opens:
   - **Categories** (left): use *New* / *New sub* to create categories, then
     type the name. *Rename*, *Delete*, ▲/▼ (reorder), *← Out* / *In →*
     (change nesting) and *Icon…* work on the selected category.
   - **All apps** (right): select one or more apps (Ctrl+click selects
     several) and click *← Add to category*.
   - **Apps in this category** (middle): reorder or remove the apps in the
     selected category.
   - To put an app straight on the strip, select it under **All apps** and
     click *Pin to strip*.
3. Close the window. Your root categories now appear on the strip, and
   FlexTaskbar keeps running in the tray. To open the window again, use
   ⚙ on the bar, *Manage categories…* in the right-click or tray menu, or just
   run the exe again.

## Portable data

Everything FlexTaskbar keeps is stored in a `FlexTaskbarData` folder next to
the exe. Up to 2.2.0 it was called `data`, which said nothing about whose it
was when the exe shared a folder with other things; a folder of the old name
is **moved across once**, the first time a newer version runs, so settings,
icons and the app cache come with it and there is nothing to do by hand. A
`data` folder that isn't FlexTaskbar's — no `config.json`, no `icons\` — is
left exactly where it is.

```
FlexTaskbar.exe
FlexTaskbarData\
  config.json           categories, custom apps, icon choices, recents, settings
  config.json.bak       the previous good version (automatic)
  apps-cache.json       last app scan, for instant startup (safe to delete)
  icons\                copies of the custom icons and indicator picture you picked
  update\               a downloaded update, until it is put in place
  crash.log             restarts and problems, newest last
  starts.log            the last 8 starts, for the Diagnostics report
```

To move or back up your setup, copy the folder, or use **Back up settings…**
on the Manage window's *Apps and settings* card. It saves one `.zip` with
`config.json` and the pictures in `icons\` (named like
`FlexTaskbar backup 2026-10-06.zip`). **Restore…** on any PC brings a backup
back:
- the whole file is checked first: every name (only `config.json` and plain
  file names under `icons/`, nothing that could reach outside the data
  folder), every size (8 MB a picture, 256 MB in all) and every checksum,
  and the settings must load, so a damaged or hand-made file changes
  nothing;
- the current settings are kept as `config.json.before-restore-<time>` in
  the data folder;
- FlexTaskbar then starts again by itself with the restored settings (the
  supervisor treats it as a requested restart, not a crash).

To remove FlexTaskbar, turn off *Start with Windows* (if you turned it on)
and then delete the folder.

If the exe's folder isn't writable (for example under `C:\Program Files`),
FlexTaskbar uses `%LOCALAPPDATA%\FlexTaskbar\` instead. The Manage window's
status line tells you which one is in use.

*Start with Windows* is the one exception to "everything in the folder". It adds
a per-user `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry pointing at
the exe. If you move the folder, the checkbox shows as off again; re-tick it to
point the entry at the new location.

The strip's reserved screen space is not stored anywhere. Windows gives it back
as soon as FlexTaskbar exits or the strip is turned off.

## Crash and hang recovery

Running `FlexTaskbar.exe` starts a tiny supervisor process with no window. The
supervisor starts the actual launcher as a second process and watches it:

- If the launcher exits for any reason other than you choosing *Exit*, the
  supervisor logs it to `crash.log` and starts it again within a few seconds.
  A tray notification then tells you it was restarted.
- When the crash is a bug in FlexTaskbar itself (a Rust panic), the launcher
  first writes what went wrong and the source file and line to `crash.log`,
  so a report can point at the cause.
- If the launcher stops responding for about a minute, it is ended and
  restarted the same way.
- If it crashes 5 times within 2 minutes, the supervisor stops trying and shows
  a message, so a broken setup can't loop forever.
- Nothing is restarted while Windows is logging off or shutting down.

Settings are saved after every change. Each save is atomic: it writes a temporary
file and then swaps it in, keeping the previous version as `config.json.bak`.
If `config.json` is ever damaged, FlexTaskbar keeps the damaged file as
`config.json.corrupt-<time>`, loads the backup, and tells you.

## Updating

FlexTaskbar can replace itself with a newer release.

- **Which version you have, and whether there is a newer one.** The Manage
  window's *Apps and settings* card ends with a line saying so — e.g.
  *FlexTaskbar 2.1.0 — up to date*, or *FlexTaskbar 2.1.0 — 2.2.0 is
  available* — with a button beside it. The button reads *Check for updates*
  until a newer release is known and *Update…* once one is, which installs it
  without asking the forge again. While a check is running the line says so
  and the button is greyed. A check started from here reports through that
  line rather than a dialog; one that finds an update still offers it.

  ![The Manage window's version line: FlexTaskbar 2.1.0, up to date, with a Check for updates button](screenshots/version-line.png)
- **Where it looks.** The releases published for the repository it was built
  from, over HTTPS. FlexTaskbar is published in two places — its home at
  [git.zacx.net](https://git.zacx.net/owner/flex-taskbar) and a public mirror
  on [GitHub](https://github.com/mzaki-raup/flex-taskbar) — with the same
  versions in both. A copy downloaded from GitHub keeps updating from GitHub,
  and one from git.zacx.net from git.zacx.net; the choice is baked in when
  the release is built, and `update_feed` under `settings` overrides it.
  *Check for updates…* at the bottom of the menu (it shows
  the running version beside it) looks now and reports whatever it finds; by
  itself the app looks **once a day**, in the background, and only says
  something when there is a newer version it hasn't been told to skip.
  Nothing is sent but the request: no identifier, no settings, no app list.
  Turn the daily check off with `"check_for_updates": false` under
  `settings`.
- **What it checks.** A release counts only if its tag is a plain version
  (`v2.0.1`), it isn't a draft or a pre-release, and it has `FlexTaskbar.exe`
  attached. The newest such release wins, and only if it is newer than the
  running version.
- **What you are asked.** A release is never installed behind your back.
  FlexTaskbar shows what is available, with the release notes, and three
  choices:
  - **Update now** — download it, check it and restart (below);
  - **Not now** — nothing happens, and the daily check offers it again;
  - **Skip this version** — that release is never offered by itself again
    (remembered as `skipped_update` in `config.json`). Anything newer is
    offered as usual, and *Check for updates…* still reports it when you
    ask for it.
- **Installing.** With your go-ahead the program is downloaded to
  `FlexTaskbarData\update\` and its SHA-256 compared with the `SHA256SUMS.txt` published
  beside it. Only if they match is anything replaced. A release published
  **without** checksums is never installed automatically — the app offers to
  open its page instead.
- **Putting it in place.** Windows won't let a running program be overwritten,
  so the running `FlexTaskbar.exe` is renamed to `FlexTaskbar.old.exe`, the new
  one takes its name, and FlexTaskbar restarts (the supervisor starts the new
  program straight away). If anything fails the old name is put back, so there
  is never a moment without a working program. The leftover `.old.exe` is
  deleted on the next start. The supervisor keeps running from it until then,
  so a second update in the same session moves the program to
  `FlexTaskbar.old-2.exe` instead. A freshly written program is often held for a few
  seconds by an antivirus scan (Defender on Windows 10 especially), so the
  supervisor keeps trying to start it for up to 30 seconds, logging the wait in
  `crash.log`. If it still can't start the program, it says so in a message
  instead of quietly stopping.
- **Without a supervisor** (`--no-supervisor`), the update is installed and
  FlexTaskbar tells you to start it again yourself.

Releases are built and published by `.github/workflows/release.yml` when a
`v*` tag is pushed — on both forges, each publishing its own; see *Building*.

## Command-line options

Run these while FlexTaskbar is running to control the running copy. They're
handy for binding to other tools such as AutoHotkey or a mouse utility.

| Option | Effect |
|---|---|
| *(none)* | Start, or open the Manage window if already running |
| `--search` | Open the search window |
| `--menu` | Show the category menu at the mouse pointer |
| `--bar` | Open the bar's *All* list with the keyboard in it (like the bar hotkey) |
| `--manage` | Open the Manage window (`--settings` does the same) |
| `--diagnostics` | Show what FlexTaskbar is costing right now (see [Performance](#performance)) |
| `--exit` | Close FlexTaskbar cleanly (it is not restarted) |
| `--reset` | Start with default settings. The current `config.json` is kept as `config.json.reset-<time>`. Only works when FlexTaskbar isn't already running. |
| `--no-supervisor` | Run without crash/hang recovery (for debugging) |

## Accessibility

- **Screen readers.** The bar and the flyouts are drawn by FlexTaskbar
  itself, so they describe themselves through Microsoft Active
  Accessibility, which UI Automation (Narrator, NVDA, JAWS) reads through
  Windows' MSAA proxy.
  - The bar is a toolbar of buttons: *All apps*, each category, pinned
    app and folder, *Link* and *Settings*. Buttons that open a flyout say
    so ("has popup", and "expanded" while it is open). Pinned apps say
    "Running" when they have a window open.
  - A flyout is a pane of its tiles or rows, with the category's name.
    Subcategories and folders open further; labels and headings are
    text. A row's kind ("Store app"…) and "running" are its description.
  - Each element reports where it is on screen, and pressing one from a
    screen reader does what a click does.
  - When the keyboard moves through a flyout (see *Keyboard control*), the
    newly focused tile or row is announced.
  - A screen reader's question is answered from the bar's or flyout's state
    at that moment; nothing is kept in between.
- **Visible keyboard focus.** The tile or row with the keyboard focus gets
  a ring in the accent colour (or the high-contrast highlight).
- **High contrast.** While a Windows high-contrast theme is on, the bar,
  flyouts, search window and settings windows use its colours:
  - its window colour behind, its text colour for text and borders, and
    its highlight for hover, open buttons and marks;
  - the bar opaque with a border, flyouts without shadows, and the
    built-in category mark instead of a picture.
  
  Your own look comes back when it is turned off.
- **Less motion.** With Windows' *Animation effects* turned off
  (Settings › Accessibility › Visual effects), nothing moves: no hover
  animation, and flyouts open and close without animating.

Both settings are followed live when you change them in Windows.

## Settings not shown in the window

These can be edited in `FlexTaskbarData\config.json` while FlexTaskbar is not running:

| Key under `settings` | Default | Meaning |
|---|---|---|
| `max_recents` | `10` | How many recently used apps are remembered |
| `show_recents_in_menu` | `true` | Show the *Recent* submenu |
| `group_all_apps_above` | `40` | Above this many apps, *All apps* is split into A–Z submenus |
| `hover_delay_ms` | `100` | How long the pointer rests on a category before its flyout opens |
| `check_for_updates` | `true` | Look for a newer release once a day (see *Updating*) |
| `update_feed` | `""` | Where to look, if not the releases of the repository this was built from |
| `file_manager` | `""` | The program *Open data folder* opens a folder with. Empty: look for Eden Explorer, then fall back to Windows Explorer |

**Opening a folder.** *Open data folder* in the Manage window opens the data
folder in [Eden Explorer](https://git.zacx.net/owner/eden-explorer) when it is
installed, and in Windows Explorer when it isn't. Eden Explorer keeps a single
window and opens each folder handed to it as a **tab**, so this adds a tab to
the window already open rather than putting another window on the pile.

It is found without being configured: beside FlexTaskbar's own folder (the two
are usually installed as siblings — `C:\Apps\flex-taskbar` next to
`C:\Apps\eden-explorer`), in the exe's own folder, under *Program Files*, in
`%LOCALAPPDATA%\Programs`, and finally on the `PATH`. Set `file_manager` to an
exe's full path to use that instead — any program that takes a folder as its
argument will do. A `file_manager` naming a program that has since been
uninstalled falls back to looking, and then to Windows Explorer: the button
always opens the folder.

Showing the bar, reserving its space, rescanning automatically and including
package managers' apps are checkboxes in the Manage window (`show_strip`,
`reserve_space`, `auto_rescan` and `package_apps` under `settings`).
Everything about its look is in the Appearance window and is stored under
`settings.appearance`.

The hotkeys are set on the Manage window's *Hotkeys* card. To turn a hotkey
off, clear its box with Backspace and click *Apply hotkeys*.

Any category can have its own hotkey too: select it on the *Categories*
card, press the keys in the *Hotkey* box under the tree and click *Set*
(an empty box takes it away). A root category's hotkey opens its flyout
from the bar with the keyboard in it; a subcategory's opens its menu at
the pointer. Hotkeys need Ctrl, Alt or Shift (or an F key), and can't be
one FlexTaskbar already uses.

## Performance

The launcher is built to cost almost nothing while idle:
- It waits on Windows messages and never polls. The bar's only timers are the
  short hover delay, started when the pointer enters a category icon, the
  flyout's close delay, and the animations' frame timers, which run only
  while an icon is moving or a flyout is opening. Running apps are followed
  through Windows' window notifications: the windows are listed again once,
  150 ms after a burst of them (and when the pointer comes onto the bar),
  with each process's program and each window's AppUserModelID looked up
  once and kept while it's open. Drawing a running mark is a set lookup. The
  supervisor wakes every 5 seconds to check that the launcher is still
  responding.
- The app scan and icon loading happen on background threads. Icons come from
  Windows' own icon cache and are kept in memory after the first load.
- The bar and its flyouts are drawn in software (anti-aliased, with
  tiny-skia) only when something changes, and handed to Windows as
  per-pixel-alpha layered windows. Apart from the hover and opening
  animations nothing moves, and there's no GPU work. An opening animation's
  frames are stretched copies of the finished flyout, not redrawn.
  Menus are native Windows popup menus.
- The search list is virtual, so it only creates rows for what's on screen.
- Nothing on the UI thread waits on a network share. A pinned folder is
  read on a helper thread and given 1.5 seconds; at most 5,000 entries are
  read however big it is. Whether a custom app's target on a share is a
  folder is asked the same way, for 300 ms, when the app list is built.
- A flyout's shadow is a blurred copy of its shape: a running-sum box blur
  (its cost doesn't grow with the blur's size), drawn once per flyout size
  and look and reused on every redraw.
- Pictures drawn on every frame of the bar (the *All* button's, the category
  indicator's) are loaded once per size and drawn from that cache without
  allocating or copying. Redrawing a flyout on hover hands its finished
  picture to Windows without copying it, and the *All* list lowercases each
  name once when sorting, not on every comparison.
- The Manage window is fully destroyed when you close it.
- The release build uses LTO and is stripped.

### Measuring it yourself

*Diagnostics…* in the tray (and right-click) menu, or
`FlexTaskbar.exe --diagnostics`, shows what the running launcher is costing:
memory (working set, private bytes and the peak), CPU time in all and on
average since it started, GDI and USER objects, handles, and how many times
the bar and the flyouts have been drawn, with the average and longest time.
Ctrl+C copies the message, and the same text is saved to
`FlexTaskbarData\diagnostics.txt`. Timing a redraw is two clock reads; nothing is
collected unless something is drawn, and nothing leaves the PC. The
supervisor process is separate and small, and isn't counted.

**Did it start by itself?** The report ends with when this copy started and
the eight before it, each said as how long after Windows itself started — so
a start within a few minutes of a boot reads *at logon*, and a later one
doesn't. Under them is what *Start with Windows* is actually set to:

```
This copy started 2 min ago - at logon, 38 s after Windows started
Started before that:
  1 d 3 h ago - at logon, 41 s after Windows started
Start with Windows: on, and set to start this copy
```

This is the one question nothing else can answer afterwards. Windows keeps no
record of having run a startup entry, and a copy that never started leaves no
trace at all — so if the bar isn't there after a reboot, there is otherwise
nothing to look at. It also catches the trap this app is prone to, being
portable: the entry can be **on but naming a copy somewhere else**, in which
case the line says so plainly and that other copy is the one Windows starts.
The starts are kept in `FlexTaskbarData\starts.log`, eight lines of two
numbers; deleting it loses nothing but the history.

### Measured numbers

Both columns come from *Diagnostics…* on the machine named. The two runs are
**not** like for like: the Wine run had 16 apps in 7 categories, the Windows
run had the machine's own 420 apps in 9 categories, which is most of the
difference in memory. Wine doesn't report private bytes, GDI/USER objects or
handles, so those lines are blank there.

| | Wine 9 (1280×800, 96 DPI, 16 apps) | Windows 11 (1920×1080, 96 DPI, 420 apps) |
|---|---|---|
| Memory (working set) after start | 33.5 MB | 56.0 MB (19.1 MB private) |
| Memory after opening flyouts 16 times | 33.9 MB (peak 39.1 MB) | 59.7 MB (peak 63.8 MB) |
| CPU while idle | 20 ms over 64 s (about 0.03 % of one core) | 31 ms over 90 s (about 0.03 % of one core) |
| Drawing the bar | 4.0 ms on average, 10.3 ms at most (836 draws, mostly hover animation frames) | 1.6 ms on average, 6.1 ms at most (802 draws) |
| Drawing a flyout | 7.9 ms on average, 25.2 ms at most (37 draws; animation frames aren't redrawn) | 2.7 ms on average, 6.3 ms at most (33 draws) |
| GDI / USER objects, handles | — | 468 / 17, 575 handles |

Run *Diagnostics…* on your own PC for numbers from your app list.

## What has been tested

**Automated, on every build.** CI builds the release exe on a Windows runner
(MSVC) and runs `cargo fmt --check`, `clippy -D warnings` and the tests there.
It then runs `tools\smoke-test.ps1`, which starts the exe it just built and
checks it through Windows itself — the things no unit test can reach:

- the bar appears, is a sensible size, and is docked against a screen edge;
- it reserves its screen space as an AppBar, and gives it back when it exits;
- a window covering the whole screen **with** a frame (an ordinary maximized
  one) leaves the bar alone, while a frameless one covering the whole screen
  takes it off the screen and closing it brings the bar back — the
  full-screen rule, and the Windows 10 false alarm it used to fall for;
- a screen reader reads it as a **toolbar** called FlexTaskbar whose buttons
  all have a name, a place on screen and something to press;
- it leaves no crash log.

The app runs from a copy with its own `FlexTaskbarData\` folder, so a FlexTaskbar
already installed is untouched, and it is stopped again whether the checks
pass or not. Run it yourself with
`powershell -ExecutionPolicy Bypass -File tools\smoke-test.ps1`.

It needs a desktop to draw on, which is a question of how the CI runner was
started rather than anything in the workflow:

- a runner started as a **Windows service** runs in session 0, which has no
  desktop. The script exits 2 and CI reports a skip rather than a failure, so
  the rest of the build still tells you what it should;
- a runner started as a **logged-on user** runs in that user's session, which
  does have one, and the checks run for real.

The service is the steadier of the two — it is up whether or not anyone is
logged in — so this is a genuine trade rather than one being simply better.
Pick the user session when you want the desktop checks; pick the service when
you want builds to happen while nobody is at the machine.

The 209 unit tests cover:
- the config format: round trips, recovering a corrupt file from the backup,
  never overwriting a good backup with a bad file, tolerating unknown and
  missing fields
- category tree operations at any depth: add, remove, reorder, indent/outdent,
  app membership, and the nesting limit (depth, subtree height, what may be
  added or indented)
- search ranking
- bar layout (the three zones, centring, overflow, the fitted dock, hit
  testing, where a dragged icon lands, where an app dragged in from a
  flyout lands: into a category or between two buttons), which edge a
  dragged bar docks to, where flyouts open for each edge (and staying on
  screen), how many levels fit on a screen, how flyout tiles run for each
  edge (rows for top and bottom bars, columns for side bars), pinning
  (including pinning at a place, or moving an app already pinned there),
  and the bar order (mixing categories and apps, moves, new and removed
  buttons)
- pinned folders: names cleaned of characters that reorder text, the
  *Open folder* label when the folder was too big to count to the end,
  hidden and system files left out, folders first, then
  by name ignoring case, the cap with the number left over, and shortcut
  names shown without `.lnk`/`.url`
- smart categories: recently installed (newest first, the day limit, apps
  that were always there left out), most used (most launches first, ties
  by name, never-launched left out), kinds and words (in the name or the
  file, ignoring case), the 48-app cap, noting new apps (the first list
  and big batches as always there, apps gone forgotten so a reinstall is
  new again), filling them at any depth while leaving hand-made ones
  alone, the rule's format in `config.json`, and that a smart category
  can't be filled by hand or hold subcategories
- high contrast and less motion: the high-contrast colours (window, text,
  highlight, grey text; light or dark), the look made opaque, bordered,
  shadowless and without a picture mark, and animations turned off
- the record of starts behind the Diagnostics report: a start soon after
  Windows counts as being at logon and a much later one doesn't (including
  exactly on the boundary), a start surviving being written and read back,
  damaged lines being dropped without losing the rest, only the newest being
  kept, and the report saying which of the two a start was
- which program opens a folder: the one `file_manager` names winning over any
  found, one it names that has since been uninstalled falling back to looking
  rather than doing nothing, the order the usual places are tried in (a
  sibling folder first), and nothing found at all meaning Windows Explorer
- an app's menu entries: *Run* sitting directly above *Run as administrator*,
  every action Windows knows being found from the verb it reports, and our own
  *Run* never being matched from a verb — a shell handler reporting nothing
  must not be read as "Run"
- the portable folder's move from `data` to `FlexTaskbarData`: a fresh install
  taking the new name, a folder left by an older version being moved across
  with its settings (and the old one gone, so it happens once), the new folder
  winning and an old one beside it being left alone, and a `data` folder that
  isn't ours — someone else's, in a folder the exe merely shares — being
  neither taken over nor renamed
- the version line in the Manage window: what it says at each stage (nothing
  looked for yet, checking, up to date, a version available, the check
  failed), what its button then offers to do (check, install, or nothing
  while a check is running), and that a failed check is never mistaken for
  being up to date
- the Windows 11 backdrop: each kind asking DWM for its own (`DWMSBT_*`),
  the bar's own fill going when one is on, the floating margin and *Fit to
  icons* not applying, *Fade* auto-hide becoming *Slide*, the background
  becoming the glass Windows shows its backdrop through while every other
  colour is left alone, high contrast turning the backdrop off, and a Windows
  that can't draw one falling back to the plain layered bar with its own
  opacity and margin intact
- an app's recent files and quick actions: every action found from the verb
  the shell reports whatever its capitals (`runas` and `RunAs` are the same
  action), verbs we don't offer ignored, the menu's shape (recent files alone,
  actions alone, one separator only where there is something on both sides,
  and the ten-file limit), and shortening a long file name in the middle so
  its extension still shows, never splitting a character
- which monitors carry a bar: the main screen wherever Windows lists it (and
  when it flags none), every screen in screen order, one screen by name, a
  chosen screen that has been detached falling back to the main one (and
  reading as *Main screen only* in the settings), no screens meaning no bars,
  the settings list and every option round-tripping to the setting it means,
  and what changes when monitors come and go: a screen in both lists keeps the
  bar it has, only a detached screen's bar goes, and nothing happens when
  neither the screens nor the setting changed
- several bars: one bar to begin with (and older configs reading as one),
  new empty bars and copies (unique names), switching back and forth with
  each keeping its pins, order and hidden categories, the next bar
  wrapping round, renaming, deleting (never the last), hiding and showing
  a category, and a deleted app leaving every bar
- saved looks: unique names ("(2)", "(3)", blank names, names tidied to one
  line and 60 characters), saving replacing
  a look of the same name, the pictures a look shows, renaming one, and a
  picture counting as in use while any saved look shows it
- settings backups: the zip round trip (including an empty file), the CRC
  check value, only `config.json` and plain picture names accepted (no `..`,
  sub-folders, drives or other files), damaged, cut-short and non-zip files
  refused, a backup without settings or with them twice refused, the size
  limit, and look files (a backup isn't a look and a look isn't a backup)
- auto-hide: the slide and fade stepping towards their target and never
  past it, where the bar goes on each edge (leaving the 2-pixel line) and
  how opaque it is part-way, and Fade waiting off screen at full opacity so
  the line still catches the pointer, and reading the Windows taskbar's
  window: which edge of which screen it is on, how thick it is, and whether
  an auto-hidden one is showing
- full-screen apps: a frameless window covering a monitor counting as full
  screen (including one reporting a rectangle a little larger than the
  monitor), a framed one covering the same monitor not counting however
  maximized it is, a window short of the monitor's edges not counting, and
  the answer worked out per monitor, so a game on one screen leaves the bar
  on the other alone
- running apps: which windows count (visible, not cloaked, titled, not a
  tool or owned window unless it asks to be shown), matching by
  AppUserModelID or program path (a web app not making its browser look
  open, an app started by bare name matching by file name, a full path only
  matching that program), and what a click does (start, switch, minimise
  the only window in front, cycle through several, Shift for another copy)
- keyboard control of the flyouts: which tile or row each arrow key moves
  to (in a grid, a short last row and a list under buttons), stopping at
  the edges, type-to-jump (name and word starts, the same letter moving on,
  wrapping round) and typed letters collecting until a pause
- flyout shadows: each style's look, the room each needs around the flyout
  (following its offset and the DPI), and the blur spreading softly while
  keeping the shadow's amount, symmetric, and safe on empty or short input
- the diagnostics report's figures: the running statistics (count,
  average, longest) and how times, sizes, durations and CPU use are written
- flyout opening animations: every style ending on the finished flyout,
  Scale growing out of its button, Drawer showing the far end first, Genie
  narrowing towards the button with no gaps between its slices, Fade and
  Slide fading in
- hover animations: the Dock-style magnification falling off with distance,
  smoothing that settles the same whatever the frame rate, the bounce and
  pulse ending, and each style's effect
- appearance settings: the default colours matching the original, the three
  themes, readable text on a custom background, opacity, the flyout border
  following the bar's unless set, the indicator style falling back to the
  badge when no picture was chosen, colour parsing and clamping
- package managers: where each keeps its programs (following its environment
  variables), which files are apps and which are the managers' own commands,
  which manager a path belongs to, spotting console programs from their
  headers, and the console command keeping the path quoted (an `&` in a
  file name staying literal, `%` and `!` refused)
- picture file names from the settings: only plain file names accepted
  (no `..`, folders, drives or UNC paths)
- telling app kinds apart from their shell names: Store/packaged apps,
  Chrome, Edge and other Chromium web apps, desktop programs, Start Menu
  shortcuts and custom browser web apps
- the *All* list: sorting by name both ways, by type, by category (an app
  under two categories in both) and by recent use; hiding types, categories
  and uncategorised apps
- the old-settings importer, including cycles in old data and bad JSON

**Manually, under Wine 9 on Linux** (not real Windows):
- the bar and its flyouts (drawn as layered windows):
  - hover a category: subcategory and app tiles
  - hover subcategories three levels deep, each flyout floating above the
    last; switching to another subcategory; an app tile closing the level above
  - the bar on each edge (bottom, top, left, right), set from *Position* and by
    dragging the bar; flyouts and three-level cascades opening the right way
    (horizontal strips from top and bottom bars, vertical ones from side bars)
    on each; dragging icons along an upright bar; the right-click menu opening
    towards the screen
  - launching from a tile on the third level, sliding between categories, launching a pinned app
  - the *All* list; sorting it by type and by category, hiding a type and a
    category from *Show* (and the title counting what is shown), the choice
    surviving a restart, and the flyout staying open while the menus are up
    and when the chosen item lies outside it
  - the hover animations: Magnify following the pointer along the bar,
    Lift, Bounce and Pulse
  - the closing animation: Genie played back into the button frame by
    frame after the pointer left
  - the flyout opening animations: Genie from bottom, top and right bars,
    Scale, Drawer and Slide frame by frame, choosing one in the Appearance
    window. Wine without a compositor shows only fully opaque or clear
    pixels, so Fade and Slide look like darkening there instead of
    see-through.
  - pinned folders: a folder pinned as a custom app getting the "opens a
    flyout" mark, its flyout (subfolders first, files, *Open folder*),
    *Docs* opening beyond on hover with its own subfolder, and clicking
    `notes.txt` opening it in Notepad
  - saved looks: saving the dark look as "Night", switching to Light, *Use
    "Night"* bringing it back (the window re-theming with it), *Export this
    look…* writing a `.flexlook` that `zipfile` checks, and *Import a
    look…* adding it as "night (2)" and switching to it
  - settings backups: *Back up settings…* writing a zip that Python's
    `zipfile` reads and checks without errors (settings and 17 pictures),
    switching to the Light theme, *Restore…* bringing Dark back after the
    confirmation, keeping `config.json.before-restore-…`, and the app
    starting again by itself; a zip with `icons/../../evil.txt` refused
    with the settings unchanged and nothing written outside the data folder
  - auto-hide: Slide and Fade hiding after the delay, coming back when the
    pointer touches the 2-pixel line at the bottom edge, `--bar` bringing
    the hidden bar back with its *All* list and the bar hiding again after
    Esc, and the two new rows on the Appearance window. With *Auto-hide* set to
    *Never* the bar stays through a window maximized over it, a window
    resized to the whole screen, and the desktop being clicked, and still
    goes for a frameless window covering the screen
  - running apps: Notepad started from the bar getting the Line mark (and
    the Dot), its row in *All* getting one, a click minimising it when in
    front and the next one bringing it back, Shift+click starting a second
    copy, and the mark going after it closes. Wine doesn't send the window
    notifications, so there the marks update when an app is started from
    the bar or the pointer comes onto the bar; and a window that closed
    without notice is checked for before switching to it, so the click
    starts the app instead.
  - keyboard control: the focus ring on opening *All* by a click and by
    `--bar`, arrow keys, typing "note" and "you" (jumping to Notepad and
    YouTube), End, Tab to the first category, Enter opening a
    subcategory and moving into it, Esc going back, Enter launching
    Notepad, Esc closing, and *All* still closing when the pointer leaves
    if no key was used. Wine doesn't give these windows the X keyboard
    focus by itself, so the tests set it with `xdotool`; Windows gives
    them the focus when they take the foreground.
  - the *Bar* and *Next bar* hotkey rows on the Manage window's *Hotkeys* card
  - screen readers, with a small MSAA test client (`AccessibleObjectFromWindow`):
    - the bar read as a toolbar named FlexTaskbar with its 14 buttons in
      order: names, roles (a button with a popup for categories, folders
      and *All*), "Category", "Folder" and "Running" descriptions, and
      screen positions;
    - a hit test at a button's centre naming that button, and pressing
      *Development* opening its flyout;
    - the flyout read as a pane named Development with its tiles;
    - focus events while arrowing through *All* (7z, then Clock, then
      Command Prompt).
  - the performance and security review: a pinned folder still listing and
    opening `notes.txt` in Notepad through the new path-only launch, and
    Ctrl+Alt+N left free for other programs with one bar, taken when a
    second bar is made (and switching bars), and freed again when it is
    deleted
  - *Animation effects* turned off in Windows: no hover animation. Wine
    keeps the old value in a running program, so the live switch is only
    seen on the next start there; on Windows the change message re-reads
    it.
  - several bars: *New empty bar…* (named in the prompt, starting with only
    the categories), *Hide from this bar* on a category, Ctrl+Alt+N going
    back and forth with each bar keeping its own buttons, *Show on this
    bar* putting the category back, *Rename this bar…*, and *Delete this
    bar* (after asking) going back to *Main* with its pins as they were
  - global hotkeys, with keys sent to the X server: Ctrl+Alt+B opening
    *All*; a category hotkey set on the *Categories* card (saved, Ctrl+Alt+1
    opening *Development* with the keyboard focus on its first tile), and a
    subcategory's (Ctrl+Alt+2 opening *Tools* as a menu at the pointer)
  - the flyout shadows, with a compositor: all six styles on category
    flyouts two levels deep and on the *All* list, choosing one in the
    Appearance window (applied and saved), the shadow stopping at the bar's
    edge, the flyout closing when the pointer rests on its shadow, hover and
    clicks in the *All* list still landing on the right row, and the Genie
    animation with a shadow
  - a picture on the *All* button: uploading it from the Appearance window
    (copied into `FlexTaskbarData\icons\` and saved), on a bottom and a side bar, and
    *Use text* bringing the word back and deleting the copy
  - each category indicator style, uploading a PNG as the indicator (copied
    into `FlexTaskbarData\icons\` and shown on the bar), and removing it
  - apps from winget, Scoop, Chocolatey and npm folders listed with their
    labels; a new program and a new Chrome web-app shortcut picked up by
    the automatic rescan a few seconds later; an npm tool opening in a
    console that stays open; a tool named `demo&echo INJECTED.cmd` running
    as itself, without the `echo` being run as a second command
  - a hand-edited config pointing the *All* picture at `..\victim.txt`:
    the picture ignored (the word shown), and *Use text* leaving the file
    alone
  - *Diagnostics…* via `--diagnostics` while running: the report shown and
    saved to `FlexTaskbarData\diagnostics.txt`, its draw counts growing after
    flyouts were opened, the lines Wine can't fill (private bytes,
    GDI/USER objects, handles) left out, and idle CPU staying flat over a
    minute
  - the settings windows in the dark theme (cards, labels, check boxes,
    sliders, lists, text boxes and drop-downs), and switching to Light and
    back with both the Manage and Appearance windows open. Wine ignores
    Windows' dark styles for push buttons and a tree's selected row, so
    those stay light there; on Windows they follow the theme.
  - the new look of the Manage, Appearance, *Arrange the bar* and
    custom-app windows (page title, cards, command bar), with their labels,
    check boxes and sliders on the card colour
  - the right-click menus (move, unpin)
  - dragging a pinned app and a category to new places, and the *Arrange the
    bar* window (buttons and dragging rows), all updating the bar live
  - *Pin to strip*
  - smart categories: *Package manager tools* filled with the five
    package-manager tools; *Most used* following launches from the bar
    (Notepad twice, then Minesweeper); switching a rule to a kind, then
    to "pad" in the name (Notepad, scratchpad, WordPad); *Recently
    installed* picking up a custom app as soon as it was added; *Stop
    filling it by itself* keeping its apps; and adding, removing and
    reordering turned off while one is selected
  - dragging apps out of flyouts: a tile pinned between two bar buttons,
    an *All* row filed in a bar category, a tile filed in a subcategory
    tile of the same flyout, an app already in that subcategory left as it
    was, letting go on the desktop and Esc both cancelling (nothing
    saved), and a click without dragging still launching the app
  - showing and hiding it
  - coming back after a crash
- the Appearance window: Light and Dark themes, fitted dock, corner radius,
  gap, opacity and accent colour (via the colour picker), and the flyouts'
  own corner radius, border width and border colour, all applied live and
  saved
- first-run Manage window
- creating four levels of nested categories, including renaming them, and the
  limit refusing a fifth (New sub and In → on a 1280×800 screen, where it is 4)
- the custom-app dialog
- the nested tray menu, launching from it, and recents
- the search window: filtering, category-path matches, no-match state
- SVG and PNG custom icons on categories and apps
- importing old .NET settings
- Start Menu fallback scan, which skips "Uninstall…" entries
- restore after a corrupt `config.json`
- `--menu`, `--search`, `--manage`, `--bar` and `--exit` reaching the
  running copy
- restart after the launcher process was killed, and the crash-loop stop after
  5 kills

**Manually, on Windows 11** (25H2, build 26200, 1920×1080, one monitor), driven by a script
that works the bar through Windows' own accessibility interface and reads back
what it sees. This is where the screenshots and the GIFs above come from. It
covered the things Wine could not show:

- the Apps folder scan on a real machine: 420 apps, with Store apps, Chrome
  web apps and winget/npm/Scoop tools each labelled, and their real shell
  icons on the bar, in the flyouts, in *All* and in search
- translucency over the desktop, the flyout shadows, and the rounded corners
  as DWM draws them
- the settings windows in Windows' own control styling, light and dark,
  including the push buttons and tree selection Wine could not style
- *Windows default* theme following a live light/dark switch: the bar
  repaints on the change message, without a restart
- high contrast turned on and off while running: the bar and its buttons
  follow the high-contrast colours and stay complete
- high-DPI: the display set to 150%, where the bar reports 144 DPI and comes
  back 72 pixels tall with everything scaled and sharp
- *Start with Windows*: the per-user `Run` value written pointing at this exe,
  and removed again when turned off
- the bar beside the real Windows taskbar, reserving its space (the desktop
  work area shrinks by the bar's height and is given back when it exits) and
  getting out of the way of a full-screen window — and **staying put** for a
  maximized one covering the whole screen, which is what Windows 10's shell
  reports as full screen. Both are checked on every build now
  (`tools\smoke-test.ps1`): a frameless window the size of the screen takes
  the bar off it and closing the window brings it back, while a framed one
  the same size changes nothing.
- a file dropped on the bar being pinned
- an app's right-click menu on the bar, for a Store app and a desktop program
  side by side: *Notepad* listing the ten files from its own jump list with
  *Run as administrator* and *Uninstall* but **no** *Open file location*
  (it has no file on disk), and *Visual Studio Code* listing its one recent
  file with all three actions. *Open file location* opened Explorer on the
  app's folder, and clicking the recent file opened it in its default program.
  A live test (`cargo test -- --ignored two_apps`) reads two real apps' jump
  lists in one process and checks each gets its own files.
- **two monitors, at different scalings**: a 1920×1080 primary at 100% beside
  a 1920×1080 secondary at 150%. *Every screen* put a bar on each, docked at
  its own screen's bottom edge, each reserving space there (both work areas
  shrank, and only by their own bar's height); each drawn at its own monitor's
  DPI — 48 pixels tall at 96, 72 at 144, with the icons and text scaled to
  match. *Main screen only* and either screen by name each gave one bar on
  exactly that screen, switched live from the Appearance window. The bar
  hotkey opened the flyouts on the screen the pointer was on, both ways round
- a Chrome **web app** launched from the bar and matched back to its window by
  AppUserModelID: *Google Keep*, pinned and clicked, came up and the bar put
  the running line under it. Earlier only a Store app had been matched
- the *Backdrop* setting on Windows 11 25H2: *Acrylic* and *Mica* both drawn
  behind the bar (the bar stops being a flat rectangle and takes the
  backdrop's tint), with icons, text, the hover animation and tooltips drawn
  over it, and switching between *Off*, *Mica*, *Acrylic* and *Mica Alt* in
  the Appearance window rebuilding the bar each time without losing it.
  Getting there needed the one thing the documentation doesn't spell out:
  GDI never writes alpha, so the window is cleared to black (all glass) and
  the picture laid over it with `AlphaBlend`, which is the only call that
  writes the alpha that stops a pixel being glass. Painting the picture
  opaquely, or copying it with `BitBlt`, leaves a flat black bar.
- the *Screens* setting on a one-monitor machine: *Main screen only*, *Every
  screen* and the screen picked by name each giving exactly one bar, docked and
  reserving its space; a name that is not attached (`\\.\DISPLAY9` in the
  settings file) falling back to the main screen rather than leaving no bar;
  and switching between all three in the Appearance window, with the bar
  rebuilt and the setting saved each time
- running apps through Windows' own window notifications, including a Store
  app (Calculator) launched from the bar and matched back by its
  AppUserModelID, with the Line and Dot marks
- the supervisor: restarting the worker after it was killed, noticing a
  frozen UI thread (every thread suspended) and replacing it, and stopping
  after five crashes in two minutes with a message
- Narrator running against the bar, and an MSAA client reading the bar as a
  toolbar with every button named, placed and pressable. To be exact about
  which interface that is: the bar answers **MSAA** (`IAccessible`, served
  from `WM_GETOBJECT`), which is what Narrator and NVDA read. It is not a
  native UI Automation provider — a UIA client asking
  `AutomationElement.FromHandle(bar)` for its children gets none — so
  anything driving the bar should ask the way a screen reader does.
  `tools\smoke-test.ps1` does.

**Found and fixed during that run:**
- *a bar on every screen crashed the app on startup*, the moment there was a
  second screen to put one on. `UpdateLayeredWindow` and `SetWindowPos` send
  messages to windows on the same thread and wait for them, so a window proc
  runs **inside** those calls — and with two bars, putting one on screen lands
  in the other's proc, which asks the list of bars for the one it belongs to.
  The list was borrowed across the call, so that second ask panicked
  (`RefCell already borrowed`) and the process died before a bar appeared.
  Everything needed is now copied out and the borrow let go before anything is
  drawn, and the picture is shared through an `Rc` so that costs a counter
  rather than a copy of the bar every frame.
- the same re-entrancy, quieter: docking a bar read and wrote "the active
  bar", and the active bar is whichever one a message last arrived at. The
  AppBar messages in the middle of docking let another bar's proc run, which
  made *that* bar active — so one screen's size and position could be written
  onto another's. Docking now names the bar it is working on by index and
  never asks which is active.
- the bar and the flyouts told screen readers they had *no* buttons at all.
  Windows serves `IAccessible` calls on an RPC worker thread, and the bar
  keeps its state in thread-locals that thread cannot see. The window is now
  asked for its list on its own thread, so Narrator and NVDA see the buttons.
  Wine dispatched those calls in-thread, which is why it passed there.
- the *Link* dialog (and the rename prompt) opened centred on their owner
  with no regard for the screen, so with the bar on the bottom edge the
  dialog hung off the bottom and its OK and Cancel buttons were unreachable.
  Both are now kept inside the monitor's work area.

**Still not verified:**
- a monitor being **attached or detached while running** — the one part of
  multi-monitor a second screen doesn't settle, since it needs one to come and
  go. The reconciling is unit tested
- a Windows taskbar on the top or a side: *Next to the Windows taskbar* was
  only seen against a bottom taskbar
- a real drag from Explorer onto the bar or the Manage window: the drop
  handler was exercised with a real `HDROP`, but not the shell's drag source
- importing old .NET settings (no previous install on the machine)
- NVDA and JAWS (only Narrator was run)
- **Windows 10 itself.** Everything here was seen on Windows 11. The
  full-screen rule is checked on every build against the *shape* of the
  Windows 10 problem — a framed window covering the whole screen, which that
  shell reports as full screen — and the fix no longer depends on what the
  shell reports at all, but it has not been watched on a Windows 10 desktop

## Building

You need Rust (stable) and Windows' MSVC build tools (the Visual Studio Build
Tools with the "Desktop development with C++" workload), then:

```powershell
cargo build --release
# -> target\release\FlexTaskbar.exe
cargo test
```

To cross-compile from Linux, install `mingw-w64`, then run
`rustup target add x86_64-pc-windows-gnu` and
`cargo build --release --target x86_64-pc-windows-gnu`. On Linux,
`cargo test` runs the platform-independent tests.

CI (`.github/workflows/build.yml`) runs on Windows with the latest stable Rust
on every branch and pull request: `cargo fmt --check`, `cargo test`,
`cargo clippy --release --all-targets -- -D warnings` and a release build, which
it keeps as a build artifact.

To publish a release, set the version in `Cargo.toml`, commit it, then tag and
push:

```powershell
git tag v2.0.1
git push origin v2.0.1
```

`.github/workflows/release.yml` runs the same checks (and refuses a tag that
doesn't match `Cargo.toml`, which would otherwise make every copy offer the
same update for ever), then publishes `FlexTaskbar.exe`, `SHA256SUMS.txt` and a
zip, with the commits since the previous tag as the notes. That is exactly what
*Check for updates…* reads — see *Updating*.

### Two forges, one history

The repository is kept at [git.zacx.net](https://git.zacx.net/owner/flex-taskbar)
and mirrored to [GitHub](https://github.com/mzaki-raup/flex-taskbar). They are
the same git history, not two copies kept in step by a tool: `origin` pushes
to both, so `git push origin main` (or a tag) lands in both places, and a
commit made on GitHub comes back with a fast-forward:

```powershell
git fetch github
git merge --ff-only github/main
git push origin main
```

If that refuses, the two sides have diverged — look before merging. Versions
and tags are made on git.zacx.net only; GitHub just builds what it is given.

The same tag runs the release workflow on both forges, and each publishes a
release of its own. The two programs differ in one constant: which forge's
releases API they poll for updates (`RELEASES_API` in `src/win/update.rs`).
The workflow sets `FLEX_RELEASES_API` when it builds on GitHub; unset, as in
every local build, it means git.zacx.net. To build a GitHub-flavoured copy by
hand:

```powershell
$env:FLEX_RELEASES_API = "https://api.github.com/repos/mzaki-raup/flex-taskbar/releases?per_page=10"
cargo build --release
```

`cargo test` checks that the program was built with the feed it was given
(`releases_api_is_the_one_this_build_was_given`), and `build.rs` tells Cargo to
rebuild when the variable changes, so a build for one forge never reuses an
object file compiled for the other.

### Source layout

```
src/main.rs          entry point
src/config.rs        config model + atomic save / backup recovery   (tested)
src/tree.rs          nested category operations                       (tested)
src/search.rs        search ranking                                   (tested)
src/striplayout.rs   icon strip layout and hit testing                (tested)
src/jumplist.rs      an app's menu: its verbs, shape and names          (tested)
src/monitors.rs      which monitors carry a bar, and the settings list (tested)
src/migrate.rs       import from the .NET version                     (tested)
src/win/mod.rs       process model, single instance, command forwarding
src/win/supervisor.rs  crash/hang restart
src/win/app.rs       state, tray icon, hotkeys, message loop, launching, icon cache
src/win/menu.rs      nested popup menus (full menu, one category)
src/appearance.rs    appearance settings and colours                  (tested)
src/anim.rs          hover animations (magnify, lift, bounce, pulse)  (tested)
src/autohide.rs      auto-hiding the bar: slide, fade, the line left, and
                     what counts as a full-screen app                 (tested)
src/backup.rs        settings backups: writing and checking the zip   (tested)
src/looks.rs         saved looks: names, their pictures                (tested)
src/folders.rs       pinned folders: what their flyouts list           (tested)
src/smart.rs         smart categories: their rules, new and used apps  (tested)
src/bars.rs          several bars: switching, making, hiding categories (tested)
src/perf.rs          Diagnostics: drawing-time statistics, wording     (tested)
src/flyanim.rs       flyout opening animations (genie, drawer…)       (tested)
src/flykeys.rs       keyboard control of the flyouts (arrows, typing) (tested)
src/shadow.rs        flyout shadow styles and blur                     (tested)
src/appkind.rs       Store app / Chrome or Edge web app detection     (tested)
src/pkgsources.rs    package managers' folders and console programs   (tested)
src/running.rs       which windows count, matching them to apps, clicks (tested)
src/allview.rs       sorting and filtering the All list               (tested)
src/release.rs       released versions: which one is newer, checksums  (tested)
src/filemanager.rs   which program opens a folder (Eden Explorer)      (tested)
src/win/watch.rs     automatic rescan when apps are installed
src/win/backupwin.rs Back up settings… and Restore…
src/win/prompt.rs    asking for one line of text (a look's name)
src/win/dragimage.rs the icon following the pointer while dragging an app out
src/win/access.rs    screen readers: the bar and flyouts as MSAA objects
src/win/diagnostics.rs  Diagnostics…: memory, CPU, objects, draw times
src/win/running.rs   following open windows (shell notifications), switching
src/win/appmenu.rs   an app's jump list and the quick actions Windows offers
src/win/backdrop.rs  Windows 11's Mica and Acrylic behind the bar
src/win/monitors.rs  asking Windows which monitors are attached, and where
src/win/strip.rs     the bars: AppBar docking, drawing, hover and clicks
src/win/flyout.rs    category and All flyouts
src/win/indicator.rs the mark on category icons (styles, own picture)
src/win/canvas.rs    anti-aliased drawing into layered windows
src/win/appearancewin.rs  Appearance window
src/win/arrangewin.rs     Arrange the bar window
src/win/searchwin.rs search window
src/win/manager.rs   Manage categories window
src/win/appdialog.rs custom-app dialog
src/win/catalog.rs   Apps folder / Start Menu scan
src/win/icons.rs     shell, WIC and SVG icon loading
src/win/launch.rs    ShellExecuteEx launching
src/win/autostart.rs Run-key toggle
src/win/paths.rs     portable data folder
src/win/update.rs    checking for a release, downloading and swapping it in
src/win/theme.rs     light/dark support (menus, search window)
src/win/ui.rs        small Win32 helpers
src/win/panel.rs     the settings windows' look: page title, cards, command bar
build.rs             generates the resource script: icon, manifest, name, version
assets/              icon, manifest, app picture
```

## Roadmap

Planned features and improvements, with their difficulty and a suggested
order, are in [ROADMAP.md](ROADMAP.md).

## Privacy

Everything stays on your machine. There is no telemetry, no analytics and no
cloud service. For *Most used* and *Recently installed*, `config.json` keeps a
launch count per app and the time each app was first seen. Only apps still
installed are kept, and nothing else is recorded.

The **one** thing that leaves your machine is the update check (see
*Updating*): an HTTPS request for the list of published releases, and the
download if you accept one. It carries nothing about you — no identifier, no
settings, no app list — only the request itself and a user agent saying which
version is asking (`FlexTaskbar/2.4.0`). The forge sees your IP address, as
any web request shows it. Set `"check_for_updates": false` under `settings`
and nothing is requested unless you pick *Check for updates…* yourself.

## Security

- **Launching.** Apps start through `ShellExecuteEx` with the program,
  arguments and folder in separate fields, never through a command line the
  app builds from text. The one exception is keeping a package manager's
  command-line tool open in a console; see *Apps from package managers* above
  for how its path is quoted.
- **Pictures.** Pictures you choose (app, category, indicator and *All*
  button icons) are copied into `FlexTaskbarData\icons\`, up to 8 MB each, and the
  settings store only the copy's file name. A name in `config.json` that
  isn't a plain file name (with `\`, `/`, `..` or a drive) is ignored, so a
  hand-edited or shared config can't make FlexTaskbar read or delete a file
  outside that folder.
- **Running apps.** Other programs are only looked at, never changed:
  their windows are listed and their processes opened for reading their
  program path (the limited "query information" right). A window is
  brought to the front or minimised only when you click its app.
- **Pinned folders.** File names are shown without the invisible
  characters that reorder text, so a downloaded `photo‹right-to-left
  override›gpj.exe` reads as `photogpj.exe`, not `photoexe.jpg`. App names
  from the Start Menu are cleaned the same way. A file opens exactly as named
  on disk: no `%VARIABLES%` are expanded in its path, so its name can't
  make it open something else. Windows' own checks (SmartScreen, "this file
  came from the internet") still apply.
- **Names you type** (bars, saved looks, smart-category words) are kept on
  one line, without those characters, and to 60 characters.
- **Screen readers.** Any program on your desktop may ask the bar and
  flyouts what they show, as Windows allows for accessibility, and press
  a button as a click would. The answers are read from the bar's state
  as it is at that moment, without changing anything, and a question
  that arrives in the middle of an update is answered empty rather than
  waited on.
- **Backups.** Restoring checks every name, size and checksum in the zip
  and that its settings load before anything is replaced, and writes only
  `config.json` and plain file names in `icons\`; the current settings are
  kept. See *Portable data*.
- **Updates** are fetched over HTTPS only (a plain-HTTP feed is refused), and
  the download is replaced into place only if its SHA-256 matches the
  `SHA256SUMS.txt` published with the release — a release without one is never
  installed by itself, only opened in the browser. The running program is
  renamed aside rather than overwritten, and put back if the swap fails.
  Windows' own checks still apply to the program that is started.
- **Settings** are plain JSON in the data folder, saved atomically with a
  backup; a corrupt file is restored from the backup rather than trusted.
- Nothing runs elevated unless you tick *Run as administrator* on a custom
  app, and then Windows asks first.

## License

[MIT](LICENSE).
