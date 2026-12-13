<h1 align="center">Redgiant Vfx Spot Clone Tracker - Frame-by-Frame Spot Removal Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat" alt="Version 2026"></p>

<p align="center"><i>Redgiant Vfx Spot Clone Tracker - spot removal, clone strokes, VFX cleanup, blemish tracking</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Redgiant Vfx Spot Clone Tracker on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Open the Setup Guide</h2>

<p align="center">
  <a href="https://lakebirdwest8184.github.io/redgiant-vfx-spot-clone-tracker/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* A Windows cleanup tool that removes spots and blemishes with clone strokes tracked across frames.
* Paint a clone stroke on one frame, then let tracking follow the blemish through the shot.
* Press Start and the tracker builds a stroke path you can scrub, adjust, and export.

## First 3 clicks

1. Click File > Open Clip and pick a footage file to load into the viewer.
2. Select the Clone Brush, hold Alt to sample clean pixels, and paint over the spot.
3. Press Space to start tracking, then review the stroke path frame by frame.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New project |
| Ctrl+O | Open clip |
| Ctrl+S | Save project |
| Space | Start or pause tracking |
| C | Switch to Clone Brush |
| Alt+drag | Sample source pixels |
| [ / ] | Shrink or grow brush size |
| Left / Right arrow | Step one frame back or forward |
| Shift+Left / Shift+Right | Jump ten frames back or forward |
| Ctrl+Z | Undo last stroke edit |

## Next steps

* **Tune tracker settings** - Open the Tracker panel and adjust search radius for fast-moving spots.
* **Build a stroke preset** - Save your clone brush and feather values for reuse across shots.
* **Export the cleaned clip** - Try ProRes or PNG sequence output from the Export dialog.

## FAQ

### Can I track a blemish that changes shape over the shot?

Yes. Add keyframe corrections to the tracked stroke whenever the spot drifts, and the path blends between your edits.

### Does the tracker handle handheld or moving camera footage?
​
It is built for that case. Enable motion compensation in the Tracker panel so strokes follow camera movement instead of the frame.

### Can I reuse a tracked stroke on another shot?

Save the stroke as a preset, then reload it on a new clip and retrack from the first keyframe.

## Notes

Redgiant Vfx Spot Clone Tracker is an independent tool for Windows. Red Giant is a trademark of its respective owner; this project is not affiliated with or endorsed by that vendor.

<!-- m:6c04d44b7a -->

