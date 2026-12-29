![ReCast](docs/recast-logo.png)


A story-friendly GTA VI mod: play the story as any of its characters. One of 84 women takes Lucia's place and one of 224 men takes Jason's, each picked in the mod's menu and dressed for each scene. The full list is in [CHARACTERS.md](CHARACTERS.md).

It grew out of Mandy's ReLove, which is discontinued. Mandy is one of the characters here.

## Screenshots

| | |
|---|---|
| ![Raul and Bae-Luxe](docs/screenshots/raul-baeluxe.jpg) | ![Dre'Quan and Vicki](docs/screenshots/drequan-vicki.jpg) |
| ![Cal and Kat](docs/screenshots/cal-kat.jpg) | ![Vicki at the motel](docs/screenshots/vicki.jpg) |
| ![The menu, Jason's tab](docs/screenshots/menu-jason.jpg) | ![The menu, Lucia's tab](docs/screenshots/menu-lucia.jpg) |

## Read this first

> [!WARNING]
> **DO NOT USE MANDY'S RELOVE AND RECAST TOGETHER. USE ONLY ONE. REMOVE THE FILES OF MANDY'S RELOVE BEFORE YOU INSTALL RECAST.**

- This is an early version. **Many of its functions have not been tested on most of the characters.** They are in the code and pass its own tests, but nobody has looked at them in the game one by one.
- Expect things that look wrong on some characters, and maybe a crash. **Back up your saves before you try it.**
- If something fails, please open an issue with the character's name, what you were doing, a screenshot and the file `protagonist-swap.log`, which is beside the mod.

## Open the menu

**Press F3 on the keyboard, or hold LB and press left on the D-pad on a controller.** The same closes it. The game slows down almost to a stop while it is open.

| | Keyboard | Controller |
|---|---|---|
| Open or close the menu | F3 | LB + D-pad left |
| Browse | Up / Down | D-pad up / down |
| Confirm | Enter | A |
| Change tab | Q / E | LB / RB |
| Favorite | F | Y |
| Back | Backspace | B |

After you pick a character, save your game and load it again to see the change.

## What everyone has

- Their own face, body, facial animation and way of walking. The voice is still Lucia's or Jason's: the mod does not change any audio.
- The outfit each moment of the story calls for: work, formal, sleep, disguises and everyday clothes.
- Their own hairstyles and make-ups at the salon and the mirror, and for the men their own hairstyles and beards at the barber's, beside the game's. What the story puts on Lucia or Jason for a scene does not go on them.
- The tattoos, nails and grillz picked while they are in that place, and the hairstyles and make-up another mod adds to the shops, such as Leonida Outfitters. They stay with that character: picking another one does not bring them along. Mandy's own two tattoos can be removed at the studio or covered by another.
- The game's exercise. The muscle and the weight Lucia or Jason gains show on whoever plays them, grown from that one's own shape. A few bodies hardly change at the levels where they already have that shape. `fitness = off` turns it off.
- The game's dirt and running make-up, and a save with dirt left in its outfits is mended. The dirt some of Jason's outfits come with stays on them.
- Their name in the game's texts, where the game names them for certain, and their picture in the phone: the game's, or a photo of the menu's.
- Their letter on the map in place of the `L` or the `J`, in the game's own lettering: on missions, where they are, and in the corner of another icon. `map_letter = off` turns it off.
- A clean way back. Once the default is picked again, or the mod is off, Lucia and Jason have their own body, hair and exercise in the next outfit, with the clothes of the save.

Lucia's place and Jason's are apart: what is picked, reset or trained for one changes nothing of the other.

## New in 1.1.0

- Fixed: clothes, hairstyles and colours you only looked at in a shop, the wardrobe or the salon stayed on the character. Now only what you pick stays. Thanks to Medved1917 and RyuzakiL19 for the reports.
- Fixed: the button for hugs and kisses was missing with other characters in Lucia's or Jason's place. Thanks to ezpz231 for the report.
- Fixed: in the shower scene some men had their clothes back on. Thanks to ezpz231 for this one too.
- Fixed: a character's own clothes could change into Lucia's or Jason's everyday ones when you loaded your save.
- Fixed: with Training Shows off, muscle could still show.
- Fixed: the "Straight Lob & Wide Headband" hairstyle that other mods add to the salon left the character bald, with only the headband.
- Added: the hairstyles, make-up, nails, tattoos and grillz of Leonida Outfitters now show on the characters and stay after a load.
- Added: Uninstall, in the Options tab. It gives Lucia and Jason their own body back, saves, and tells you when the mod can be deleted.
- Improved: it works beside more mods that add clothes, shops or hairstyles.

## DISCLAIMER

- This is a free, unofficial fan project. It is not affiliated with, endorsed by or sponsored by Rockstar Games or Take-Two Interactive. Grand Theft Auto and its characters belong to their owners.
- It contains no files of the game: no models, textures or audio. The menu's pictures (portraits, phone photos and map letters) were made for it: captures of the characters, and letters set in the game's own lettering. It has its own code, the numbers that identify pieces and places the game already has, and a few bytes used only to recognise the supported game version.
- It does not include, link to or help to obtain the game. You need your own copy.
- It is for the story mode only. It does not touch online play and gives no advantage over other players.
- The scripts in `tools` are optional helpers that generated parts of the source. They are not part of the compiled mod, and you do not need to run them.
- It is provided as it is, without warranty. Back up your saves and use it at your own risk.

If you own any of the material and have a concern, please open an issue.

## Tested with

Only one computer: the Xbox version 1.0.2.1, vodka and VISE 0.4.0 (the current menu, with VISE 0.9.10), with an NVIDIA card. On any other game version the mod finds that the code differs and stays off.

## Known limits

- **Only women can take Lucia's place, and only men Jason's.** The story's outfits are made for the body of each one. With a woman in Jason's place, or a man in Lucia's, those outfits break, so the menu does not offer it yet.
- The voice, the spoken lines and their subtitles are still Lucia's or Jason's.
- Bodies very different from Lucia's or Jason's may show some skin through tight clothes, or clothes that do not sit well.
- The story's wigs and hairstyles do not show on the characters.
- Some characters have few hairstyles of their own, or none besides the one they come with.
- About a third of the characters are named by no text of the game for certain: those texts keep the lead's name.
- Some small pictures and icons of the game can still show Lucia or Jason, or their letter. An icon the game puts on the map before our letter is in may keep the lead's until the game makes it again.
- Do not reload VISE's scripts while someone else is in Lucia's or Jason's place. Restart the game instead.
- With the character's own model, the original author saw missing voice, no melee and a red health bar until a save and load made while playing as that lead. That was with other characters and has not been checked here. If it happens, use `lucia_body = own`.

## Install

Back up your saves first. It takes the place of Mandy's ReLove: do not use both at once, so take that one's files out before. Then copy into the folder of VODKA:

- `mod/recast.asi` into `plugins`.
- `menu/recast.luau` and the whole folder `menu/recast-retratos` into `scripts`.

In the zip of the release they are already in `plugins` and `scripts`.

If you have Mandy's ReLove, or a ReCast downloaded when its files still had the old names, delete these first: `plugins/mandy-love.asi`, `scripts/mandys-relove.luau` and `scripts/mandys-relove-reset.luau`. While `mandy-love.asi` is there, ReCast stays off and says so in `protagonist-swap.log`.

`menu/mandys-relove-reset.luau` is not needed: it is the page of Mandy's ReLove, kept here for the tests of the code.

The menu opens with F3, or LB + D-pad left. The settings are in `protagonist-swap.ini`, written beside the mod on the first run. Mandy's ReLove uses a file of the same name.

## Removing the mod

Do not just delete the file: your save has the character's body in it, and without the mod Lucia or Jason could be invisible.

1. Back up your saves.
2. Open the mod's menu, go to Options and press **Uninstall**.
3. Save your game, then load that save. The mod is off from there on, and the game tells you each step: who is coming back, who you have to play as, or whose clothes to change at the wardrobe.
4. When Lucia and Jason have their own body, the game saves by itself. If it cannot, you are asked to save.
5. Wait for "Saved. You can delete the mod now.", close the game and remove the files.

The same button says **Turn the Mod On Again** once it was pressed. Without the menu, set `mod = off` in `protagonist-swap.ini` with the game closed and load your save: the rest is the same, and `protagonist-swap.log` says when a save is clean.

## Build

`cargo build --release --locked` (Rust; with the GNU toolchain, MinGW-w64 in the PATH). Rename `target/release/protagonist_swap.dll` to `recast.asi`.

## Licence and credits

GPL-3.0-or-later, see `LICENSE`. You may use, change and share it, with the source and these credits kept.

- [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory: the mod this is based on.
- **KLVS and Z-ROX**: the item tables in `src/zrox.rs`, see `NOTICE-Z-ROX.md`.
- [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor): the way clothes are put on another character.
- Darner (TrustNo1 and contributors): the hooks in `src/hook.rs`.
- Menyoo DX12 (joeplenty): the character keys.
