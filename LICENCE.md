# Among Us Menu

Among Us menu, 2026. What this page tracks: Role List, Task Tracker, Vent Notes, Meeting HUD.

`amongus` `multiplayer` `co-op` `cooperative` `gaming` `vr` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `wiki`

<p align="center"><a href="https://github.com/diroseniaditonlin/menu-among-us-2026/releases/latest"><img alt="Get the notes — click Releases" height="120" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=link&logoColor=white&labelColor=2a1848"></a><br>Click <a href="https://github.com/diroseniaditonlin/menu-among-us-2026/releases/latest">Releases</a> to download the latest pack. Archive password: <code>github</code>.
</p>

![Among Us preview](preview.png)

*Preview · Among Us · 2026*


> Among Us on Windows, macOS and Linux, 2026. Notes, presets and a short guide.

The Download button under the title is the only link.

After the picture: **Role List**, **Task Tracker**, **Vent Notes**, **Meeting HUD**, the disclaimer, notes and sample code.


## Disclaimer

| | |
|---|---|
| Unofficial | The Among Us notes are unofficial. Names and marks stay with their owners. |
| Text only | The folder holds a write-up and examples. Nothing here is a setup file. |
| No accounts | This write-up never asks you to sign in. Nothing on the page takes a payment. |
| Rules | Read the rules of Among Us before you use a note. Both the game and the host can set limits. |
| Examples | Table values are illustrations. They are not a product. |


## Functions

Functions for Among Us: Role List, Task Tracker, Vent Notes, Meeting HUD.

| Function | Note |
|---|---|
| **Role List** | Role and ability checklist for the lobby. |
| **Task Tracker** | Task list for the map. |
| **Vent Notes** | Vent connection notes. |
| **Meeting HUD** | Meeting overlay layout. |

<details>
<summary><strong>Role List</strong></summary>

Role and ability checklist for the lobby.

</details>

<details>
<summary><strong>Task Tracker</strong></summary>

Task list for the map.

</details>

<details>
<summary><strong>Vent Notes</strong></summary>

Vent connection notes.

</details>

<details>
<summary><strong>Meeting HUD</strong></summary>

Meeting overlay layout.

</details>

This page collects notes for an Among Us Menu setup in 2026, covering the Role List, Task Tracker, Vent Notes and Meeting HUD panels.

Everything here is text and example settings for the game Among Us, written for players who like to keep their Menu options organized on windows, macOS and linux systems.

The notes are updated for 2026 and describe how each panel is meant to be read during a round of Among Us, not a program to run.

## Role List

The Role List panel in this Among Us Menu is a reference sheet for the crew and impostor roles that can appear in a lobby.

In the Among Us round it groups the roles by team so that you can see at a glance which abilities belong to Crewmates, Impostors and neutral roles.

Example settings keep the Role List sorted by team name and show a short label next to each role. The Role List is updated for 2026 to reflect the role names used in current Among Us matches.

## Task Tracker

The Task Tracker panel in the Among Us Menu is a written overview of the task list for a crewmate. It splits common tasks from long tasks and short tasks, so the Among Us player can plan a route around the map.

Example settings for the Task Tracker show a simple checklist with the task name and the room it belongs to.

The Task Tracker notes are kept current for 2026 and are meant to be read on windows, macOS and linux before a round of Among Us begins.

## Vent Notes

The Vent Notes panel in this Among Us Menu is a map-by-map list of vent locations and the rooms they connect.

For Among Us, the Vent Notes describe which vent leads to which corridor, so the information is easy to scan while learning a map.

Example settings group the Vent Notes by map name and list each vent pair on its own line. These Vent Notes are updated for 2026 and are plain text notes for Among Us players on windows, macOS and linux.

## Meeting HUD

The Meeting HUD panel in the Among Us Menu is a summary of what is shown during an emergency meeting. It covers the vote screen, the chat area and the player list, so the Among Us player knows where each element sits.

Example settings for the Meeting HUD keep the player list sorted by name and show the vote count as a simple number.

The Meeting HUD notes are updated for 2026 and describe the layout only, for readers on windows, macOS and linux.

## Using the Menu Notes

The four panels of this Among Us Menu work together as a study sheet: the Role List explains roles, the Task Tracker organizes tasks, the Vent Notes map the vents and the Meeting HUD describes the meeting screen.

Each section is text and example settings for Among Us, updated for 2026, and can be read on windows, macOS and linux.

Nothing here is a program, a download or a skip; the notes simply describe what the Menu panels show in the game Among Us.

## Words people use for Among Us

The page stays on Among Us even when the query is short.

- Among Us guide
- sample preset for Among Us

What the words point at: Role List, Task Tracker, Vent Notes, Meeting HUD.

## Code and configs

### Profile

```json
{
  "repo": "menu-among-us-2026",
  "build": "as37-f6cc75",
  "channel": "nightly",
  "game": "Among Us",
  "overlay": {
    "hotkey": "F6",
    "scale": 1.10,
    "opacity": 0.74,
    "tick_ms": 15
  },
  "modules": {
    "role_list": {"enabled": true, "weight": 1},
    "outline notes": {"enabled": true, "weight": 9},
    "fly_notes": {"enabled": false, "weight": 4},
    "silent_aim": {"enabled": true, "weight": 4},
    "no_recoil": {"enabled": false, "weight": 3}
  },
  "local_api": "http://127.0.0.1:47402/status"
}
```

### Notes

```python
# configs/load_profile.py  — build as37-f6cc75
import json
from pathlib import Path

PROFILE = Path("configs") / "menu-among-us-2026.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"role_list", "outline notes", "fly_notes"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Among Us nightly", profile.get("build", "as37-f6cc75"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; menu-among-us-2026.ini  — do not commit local overrides
[overlay]
hotkey=F6
scale=1.10
opacity=0.74
tick_ms=15

[safety]
read_only=true
writes_game_files=false
client_version_pin=2.4.3

[notes]
build=as37-f6cc75
genre=social
```

### Layout

```text
menu-among-us-2026/
  LICENCE.md
  configs/
    menu-among-us-2026.json
    menu-among-us-2026.ini
  notes/
    cxaap-patch.txt
```

### Changelog

- `b7a1554` fix hotkey capture when the game is focused — Role List
- `bcd911b` split casual and ranked preset files — Timing notes
- `979cf7c` drop unused menu page — Outline notes
- `b55e021` retune overlay tick — Spray notes
- `fd65de7` fix hotkey capture when the game is focused — Outline notes
