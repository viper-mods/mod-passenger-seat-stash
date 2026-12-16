# Changelog

## v0.2.12

- **Fixed: rebound hotkeys no longer revert to `Numpad3` / `Numpad9`.** When running under a
  runtime whose folder has its own `mods/` directory (such as LARP or a `.viper-rt-*` folder),
  startup keybind seeding previously wrote a stale `mods/viper_passenger_seat_stash.toml` with
  default `Numpad3` / `Numpad9` into that runtime folder, and the one-time legacy key migration
  (`hotkeys::moved_binding`) treated any mismatch against that stale file as a migration —
  silently overriding player-rebound keys (such as `4` / `5` or `none`) back to `Numpad3` /
  `Numpad9`. Both seeding and migration now require `mods/viper_passenger_seat_stash.dll` in the
  target folder, and `moved_binding` only applies when the embedded binding is genuinely one of
  the pre-0.2.5 defaults (`Alt+S` / `Alt+Y`).

## v0.2.11

- **Fixed: double presses in mod menus.** With several mods installed, one tap of an arrow key,
  Enter, the D-pad or A / Cross could count twice (moving two rows, or selecting and then closing
  the menu). Built on VIper 08494111, which stops the controller copy that older mods needed from
  being read a second time; one updated mod with a menu fixes it for every mod menu.

## v0.2.10

- **New controller chord: View + D-pad down** (hold it, 600 ms) opens the mod menus, instead of L3 + R3, which also is the game's focus mode. Change it with `pad_menu_chord` under `[viper]` in this mod's settings (for example `"L3+R3"` for the old one), and `pad_menu_hold_ms` for the hold time. Every mod uses the same chord. Arrow keys and controller buttons count once in menus. New: `game_language` under `[viper]` runs the game in any of its 13 languages, Japanese included (VIper 3b3fe10f).

## v0.2.9

- **Controller menus work alongside every other mod**: **L3 + R3** opens the newest mod's "VIper Mods" picker even when older mods are installed, and while any mod menu is open the game gets no controller or menu-key input at all (B no longer punches, D-pad up no longer opens the phone) until you let go of the buttons. Native DualSense under every runtime, LARP included (VIper 707533a1).

## v0.2.8

- **Controller menus**: this mod's menu now works with a controller, a native DualSense included. Press **L3 + R3** to open it (with several mods, pick it in the "VIper Mods" list); the D-pad or left stick moves, A / Cross selects, B / Circle goes back, LB / RB change pages, and L3 + R3 closes it. `[viper] pad_menu = false` in its settings turns this off (VIper aa18256e).

## v0.2.7

- **Fix: no more crash when the menu opens.** The previous release was built on a VIper menu change (text that shrinks to fit) that made the game crash with a "device removed" error whenever this mod's menu opened. The menu is back to the VIper 0.2.24 one; your keys and settings are kept (VIper 8711262f).

## v0.2.6

- Quick Inventory: Inventory Anywhere without the VIper menu. On a controller, hold LB (the
  game's weapon wheel opens as usual) and press LT / RT: a picker steps through every weapon you
  carry and every weapon in Inventory Anywhere. D-pad Up / Down switches to your saved outfits
  #1-#3. Let go of LB to draw or take back the weapon shown (or wear the outfit). B cancels and
  X stores the weapon in hand. An LB hold without a trigger is still the game's wheel, and an LB
  tap still holsters / draws. Settings in `[mod]`: `quick_controller`, `quick_hold_button` (LB,
  RB, View, ...), `quick_swap_triggers`. Asked for in #mod-requests: "press LB and change
  weapons with LT and RT, as if I'm opening the car inventory".
- The Inventory Anywhere key (Num 9) now opens Quick Inventory: Left / Right browse, Up / Down
  switch rows, Enter uses, X stores the weapon in hand, Backspace or Num 9 closes. Storing all big
  guns and saving outfits stay on the menu's Inventory page (Num 3 or the mod menu key).
- The game's own vehicle-inventory menu can't be opened on foot: it is game code tied to a
  vehicle, so Quick Inventory is this mod's own picker.

## v0.2.5

- Built on VIper framework 9d713180: menu text that is too long now shrinks, then ends in "…".
- New default keys, plain number-pad keys: the stash menu shortcut **Num 3** (was Alt+S) and
  Inventory Anywhere **Num 9** (was Alt+Y). Keyboard and Mouse Settings uses Alt to switch
  shoulders and S to move, so the old chords also did that. Keys still on the old defaults (which
  earlier versions wrote into the settings file) move once, in the same game; keys you set yourself
  stay. The menu shows the key you actually have.

## v0.2.4

- Inventory Anywhere (new `inventory_anywhere` key, default Alt+Y, also a row in the menu): the
  trunk without a vehicle. Wear saved outfits #1-#3 or save what you wear into them anywhere,
  store the weapon in hand or all your big guns, and take any one back with its ammo. Stored
  weapons are kept across game sessions. Asked for in #mod-requests ("Inventory from anywhere").
- Taking a weapon back from the seat, the straps or Inventory Anywhere when the game has no free
  slot for it no longer loses it: it stays stored and a message says why.
- Shorter menu titles and rows, so none are cut off.

## v0.2.3

- Repository created from the VIper monorepo (`mods/examples/passenger-seat-stash`). Same behaviour as the
  store's v0.2.3.
