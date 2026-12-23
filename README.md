![ReCast](docs/recast-logo.png)

# ReCast

A story-friendly GTA VI mod: play the story as any of its characters. One of 84 women takes Lucia's place and one of 224 men takes Jason's, each picked in the mod's menu and dressed for each scene.

It grew out of Mandy's ReLove, the same mod for Mandy alone, which is based on [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal.

## Read this first

> [!WARNING]
> **DO NOT USE MANDY'S RELOVE AND RECAST TOGETHER. USE ONLY ONE. REMOVE THE FILES OF MANDY'S RELOVE BEFORE YOU INSTALL RECAST.**

- This is an early version. **Many of its functions have not been tested on most of the characters.** They are in the code and pass its own tests, but nobody has looked at them in the game one by one.
- Expect things that look wrong on some characters, and maybe a crash. **Back up your saves before you try it.**
- If something fails, please open an issue with the character's name, what you were doing, a screenshot and the file `protagonist-swap.log`, which is beside the mod.

## What everyone has

- Their own face, body, facial animation and way of walking. The voice is still Lucia's or Jason's: the mod does not change any audio.
- The outfit each moment of the story calls for: work, formal, sleep, disguises and everyday clothes.
- Their own hairstyles and make-ups at the salon and the mirror, and for the men their own hairstyles and beards at the barber's, beside the game's. What the story puts on Lucia or Jason for a scene does not go on them.
- The game's exercise. The muscle and the weight Lucia or Jason gains show on whoever plays them, grown from that one's own shape. A few bodies hardly change at the levels where they already have that shape. `fitness = off` turns it off.
- The game's dirt and running make-up, and a save with dirt left in its outfits is mended. The dirt some of Jason's outfits come with stays on them.
- Their name in the game's texts, where the game names them for certain, and their picture in the phone: the game's, or a photo of the menu's.
- Their letter on the map in place of the `L` or the `J`, in the game's own lettering: on missions, where they are, and in the corner of another icon. `map_letter = off` turns it off.
- A clean way back. Once the default is picked again, or the mod is off, Lucia and Jason have their own body, hair and exercise in the next outfit, with the clothes of the save.

Lucia's place and Jason's are apart: what is picked, reset or trained for one changes nothing of the other.

## DISCLAIMER

- This is a free, unofficial fan project. It is not affiliated with, endorsed by or sponsored by Rockstar Games or Take-Two Interactive. Grand Theft Auto and its characters belong to their owners.
- It contains no files of the game: no models, textures or audio. The menu's pictures (portraits, phone photos and map letters) were made for it: captures of the characters, and letters set in the game's own lettering. It has its own code, the numbers that identify pieces and places the game already has, and a few bytes used only to recognise the supported game version.
- It does not include, link to or help to obtain the game. You need your own copy.
- It is for the story mode only. It does not touch online play and gives no advantage over other players.
- The scripts in `tools` are optional helpers that generated parts of the source. They are not part of the compiled mod, and you do not need to run them.
- It is provided as it is, without warranty. Back up your saves and use it at your own risk.

If you own any of the material and have a concern, please open an issue.

## What changed from Mandy Love

- Lucia is built from Mandy's model (`lucia_body = theirs`, on by default). `own` goes back to Lucia's model in Mandy's look. It applies at the next load.
- Outfits put on by cutscenes are looked up under Lucia's model. With Mandy's model the game did not find them and dropped the change.
- An outfit the game has already prepared correctly is left as it is. Where one has to be changed, it is made ahead of the scene when possible, so the one before does not show.
- Copies made for scenes wear what Lucia wears at that moment.
- Lucia's skin and hair are never left on Mandy. Mandy's own clothes are not mixed into Lucia's outfits.
- Builds with MinGW as well as MSVC.
- Removed: the key that took her clothes off, and code for other characters and for patching outfit data in memory, which this build did not use. The mod no longer reads the keyboard.

## Tested with

Only one computer: the Xbox version 1.0.2.1, vodka and VISE 0.4.0, with an NVIDIA card. On any other game version the mod finds that the code differs and stays off.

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

The menu opens with F3. The settings are in `protagonist-swap.ini`, written beside the mod on the first run.

## Removing the mod

Do not just delete the file: your save has the character's body in it, and without the mod Lucia or Jason could be invisible.

1. Back up your saves.
2. Set `mod = off` in `protagonist-swap.ini`, with the game closed.
3. Load your save and play as the one you had changed. Wait about a minute, then change their clothes once at the wardrobe. If you changed both, do it with both.
4. Look in `protagonist-swap.log`: it says when a save is clean.
5. Save in a new slot, close the game and remove the mod.

## Build

`cargo build --release --locked` (Rust; with the GNU toolchain, MinGW-w64 in the PATH). Rename `target/release/protagonist_swap.dll` to `recast.asi`.

## Licence and credits

GPL-3.0-or-later, see `LICENSE`. You may use, change and share it, with the source and these credits kept.

- [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory: the mod this is based on.
- [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal: the Mandy-only version.
- **KLVS and Z-ROX**: the item tables in `src/zrox.rs`, see `NOTICE-Z-ROX.md`.
- [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor): the way clothes are put on another character.
- Mandy Total Conversion Overhaul by fxceless: the names of most clothing slots and the way to look them up, in `src/slots.rs`.
- Darner (TrustNo1 and contributors): the hooks in `src/hook.rs`.
- Menyoo DX12 (joeplenty): the character keys.
