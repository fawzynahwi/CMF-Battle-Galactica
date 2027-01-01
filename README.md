<p align="center">
  <img src="previews/icon.png" width="128" alt="CMF Battle Galactica icon">
</p>

<h1 align="center">CMF Battle Galactica</h1>

<p align="center">A relaxing dot-matrix arcade game in white and red for the CMF Watch 3 Pro.</p>

| Start | Playing | Resume | Leaderboard |
|---|---|---|---|
| <img src="previews/start.png" width="200"> | <img src="previews/playing.png" width="200"> | <img src="previews/resume.png" width="200"> | <img src="previews/leaderboard.png" width="200"> |

*Previews are mockups, not captured from a watch.*

## Controls
- **Start:** tap
- **Move:** drag, or turn the crown (short vibration per click)
- **Exit:** press the crown
- **End the run:** shake your wrist while playing, or reopen the game and tap **End run**

## Rules
- Shoot a path through the grid before it reaches your ship.
- If it reaches you, you lose a heart and the bottom four rows are cleared.
- You start with three hearts and can hold up to five.
- Armoured gunships take three hits.
- You fire one bolt until the first boss falls, then two.
- The grid speeds up after bosses 1, 2, 5 and 10.
- A boss arrives after 18 waves, later up to 30. There are 20 bosses, each with its own shape and mix of movement and attack. After the last one the waves go on.
- Points per enemy and per boss grow with each stage.
- A boss shot costs a heart. Beating a boss gives bonus points and a heart.
- Ten quick hits in a row give a 10 point bonus and a buzz.

- Destroyed blocks burst into sparks, and the ship banks as it moves.

## Power-ups
Shoot them to use them. One of each appears every 10 rows outside boss fights.

| Power-up | Effect |
|---|---|
| Heart | One extra heart |
| Three bars | One extra bolt for about 8 seconds (up to three) |
| Vertical cross | Laser for 1.5 seconds that chips the nearest block above the ship |
| Snowflake | Freezes the grid for 5 seconds |
| Bomb (four hits) | Clears the 5×5 area around it |

## Settings
Tap **Settings** on the start or resume screen.

- **Name:** turn the crown to change the marked letter, and tap `<` or `>` to move. Up to 13 letters and numbers.
- **Accent:** tap the colour bar to cycle Red, Orange, Yellow, Green, Teal, Blue, Violet and Pink. A name ending in "Leader" follows the colour, such as Violet Leader. It replaces the red in the game; the app icon stays red.
- **Done:** saves your choices.

## Saving and scores
- Your run is saved every 3 seconds and when you exit. On return, pick **Resume**, **Restart** or **End run**.
- Fawzy holds the top score of 5,500,000. Your best is ranked against him and four colour Leaders.

## Build
1. Push this folder to a GitHub repository.
2. **Build CMF Battle Galactica** runs on every push, or start it from **Actions**.
3. Download the `cmf-battle-galactica` artifact and unzip it to get the `.wp2app` file.

## Release
Push a tag such as `v5` (`git tag v5 && git push origin v5`) to publish the `.wp2app` as a GitHub release.

## Install
Needs the patched Watch 3 Pro firmware and a current App Loader. Install the `.wp2app` like any other app.

## Layout
- `src/main.rs`: the game (speed, vibration and colours are near the top)
- `icon.svg`: app icon
- `.github/workflows/build.yml`: the build
- `.github/workflows/release.yml`: tagged releases
- `previews/`: README images

## Store submission
Run `bash submit.sh` to open a pull request on `fmctools/apps`. Raise `version` in `store.toml` for each update.
