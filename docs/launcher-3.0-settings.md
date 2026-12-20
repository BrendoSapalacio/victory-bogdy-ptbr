# Launcher: game settings from the engine's schema (V3.0)

The launcher no longer keeps its own copy of the game's settings for an engine that has a
settings schema. The contract is `docs/settings-v3.md` of the engine; this is the launcher's part.

## Files (in `%LOCALAPPDATA%\VIctoryBogdy\data\7952987A\`; on Linux the same folder below the launcher's data folder)

| File | Who writes it | What the launcher does |
|---|---|---|
| `settings.ini` | the launcher (game closed), the engine (F10, requests) | reads it, writes it with the engine's save protocol |
| `settings.schema.json` | the engine at every start; a copy in the package at `scripts\settings.schema.json` | builds the Play page's rows from it |
| `effective.json` | the engine | shows origin, lock and "next start"; trusted only while the game runs |
| `settings.request` | the launcher (game open) | `key = value` lines, merged and renamed into place; the engine takes and deletes it |

A version is in single source mode when its package has the schema, or the data folder's copy is the
same engine's own. An older engine never takes a newer engine's copy. Without a schema nothing changes: the
old Play page, `VICTORY_F10_START` and the other variables are used as before.

## Rules

* Valid values are the schema's `values` plus `default`; rows are offered `default` plus `offers.amd`.
* A preset row (`picture_mode`, `texture_preset`) also writes its `implies` keys, as F10 does.
* The start sends none of the old game-setting variables to such an engine; the picture mode of the file decides `-Console`.
* The first start of a version carries the old launcher choices into the file, once, only over `default` values.
* The engine menu is F10 and Bogdy Menu is F2.

## Kept for older engines only

`F10_OPTIONS` (`f10.rs`), `amd-settings.txt` and `MENU_ALLOWED` (`settings.rs`, `lib.rs`) are what engines
before V2.4 and V2.2 read; a single-source version never uses them.