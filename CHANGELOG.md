# Changelog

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
