# Passenger Seat & Bike Stash

Use a car's passenger seat like a trunk: change into saved outfits #1-#3 (saved from the menu away from vehicles), stash the weapon in hand or Store All Big Guns (long guns only: pistols, binoculars and the fishing rod stay on you) and take any one back. Motorcycles: strap up to 2 rifles/shotguns (no storage box). Bicycles: 1 strapped rifle. Police spot strapped rifles. INVENTORY ANYWHERE: the trunk without a vehicle: wear or save outfits #1-#3 and store any weapon or all big guns, then take any one back, anywhere; stored weapons are kept across game sessions. QUICK INVENTORY (no menu needed): on a controller hold LB and press LT/RT to browse every weapon you carry or stored, D-pad Up/Down for outfits #1-#3, let go of LB to use it (a plain LB hold or tap is still the game's wheel and holster); on keyboard press Num 9. Num 3 opens the menu (v0.2.6).

A [VIper](https://github.com/viper-community/viper) mod for GTA VI. Install it from the mod store
in the VIper launcher.

## Building

```sh
rustup target add x86_64-pc-windows-msvc
cargo build --release --locked
```

The DLL is `target/x86_64-pc-windows-msvc/release/viper_passenger_seat_stash.dll`.

## Releasing

Bump `version` in `Cargo.toml`, add a `## v<version>` section to `CHANGELOG.md`, and merge the
change into `main` through a pull request. GitHub Actions builds and attests the DLL, and the
VIper marketplace publishes it after its checks. See
[docs/mod-repos.md](https://github.com/viper-community/viper/blob/main/docs/mod-repos.md).

Don't edit `.github/` or `CODEOWNERS`: they come from the VIper template.

## License

GPL-3.0-or-later. See `LICENSE`.

## Credits

- **deidarazika** (`@davii02_`, [Discord](https://discord.com/users/734985859191013510)) — original Stash in Vehicles With No Trunk request
- **RodWarrior** (`@rodwarrior`, [Discord](https://discord.com/users/211567546820722691)) — Inventory from Anywhere request
