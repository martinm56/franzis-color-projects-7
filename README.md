<h1 align="center">Franzis Color Projects 7 - Photo Color Grading and Style Editor for Windows 10/11</h1>

<p align="center"><i>Franzis Color Projects 7 is a color grading and style editor for Windows that applies film-inspired looks and selective color corrections to photographs. It is aimed at hobbyist and enthusiast photographers who want a finished look quickly without building layers by hand.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Franzis Color Projects 7 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://martinm56.github.io/franzis-color-projects-7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Franzis Color Projects 7

Franzis Color Projects 7 is a photo color grading and style editor from Franzis, a German software publisher known for its photography and image tools. It differs from a full layered editor like Photoshop in that it centers on looks and presets rather than manual compositing, and it differs from a basic filter app in that it exposes selective correction, tone mapping and texture controls underneath each style.

The program was built for hobbyist and enthusiast photographers working on Windows with large JPEG and RAW libraries from DSLR and mirrorless cameras. It opens a photo, lets you browse over 200 film look presets, then refine the result with selective color edits and texture overlays before exporting. It typically sits alongside a catalog tool like Lightroom for browsing and a full editor for retouching, serving as the step where the final mood and grade of an image get decided.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core Intel or AMD, 1.6 GHz | Quad-core Intel or AMD, 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 11 capable with 512 MB video memory | DirectX 12 capable with 2 GB video memory |
| Storage | 2 GB free space for program files | 10 GB free space on an SSD for photo libraries and scratch |
| Camera formats | JPEG and common TIFF files | JPEG, TIFF and RAW files from supported camera models |

## What It Does

* Applies over 200 film-style look presets to a photo in a single click, covering classic slide, negative and cinema-inspired color treatments.
* Lets you dial a preset's intensity up or down so the grade blends with the original image instead of replacing it outright.
* Restricts a color correction to a specific hue range, so you can shift skin tones or deepen a sky without altering the rest of the frame.
* Adjusts brightness across shadows, midtones and highlights separately using tone mapping controls on a single image.
* Overlays paper, grunge and light-leak textures to add grain or analog character to a digital capture.
* Saves a combination of edits as a custom preset you can apply to the next photo in a batch.
* Exports the graded result to JPEG or TIFF at a chosen size and quality for print or web.

## Why It's Useful

A lot of people come back from a trip with a few hundred photos and no patience for building a grade one layer at a time. Picking a film look and adjusting its strength gives a consistent feel across the whole set in minutes, which matters when the alternative is each image getting its own ad hoc set of slider moves.

The selective color tool solves a problem that global filters cannot. Warm up a whole photo and the faces go orange along with the sunset, but restricting the shift to reds and oranges lets you push the sky while leaving skin alone. That is the step that separates a filter from a grade, and it is the reason the program exists rather than just being a preset browser.

Textures and tone mapping are useful when a modern camera's output looks too clean. A bit of film grain or a paper overlay can make a portrait feel analog, and separate shadow and highlight control rescues shots where the exposure was borderline. None of this requires a plugin chain or a separate license.

## Getting Started

1. Run the Franzis Color Projects 7 installer, accept the license, and let it finish on a machine running Windows 10 or 11 in 64-bit.
2. Launch the program and open Preferences to set the default output folder and export format, so finished files land somewhere you can find them.
3. Click Open Image and pick one photo from your library to work on.
4. Browse the preset categories on the left, click a look, and drag the intensity slider to blend it with the original.
5. Switch to the Selective Correction panel and adjust a hue range, then press Save or Export to write the finished JPEG or TIFF.

## Common Tasks

**Apply a consistent grade to a batch.** Pick a preset and intensity you like on the first photo, choose Save as Custom Preset, then open the batch panel, add the remaining files, select your preset and run the export.

**Fix skin tones after a warm grade.** Open the Selective Correction panel, pick the skin hue range with the eyedropper, and pull saturation or shift the hue slightly while watching the rest of the frame stay neutral.

**Add film grain to a flat digital image.** Open the Texture panel, choose a grain or paper overlay, lower the opacity until the effect reads as texture rather than noise, and export.

**Recover a backlit shot.** Use the Tone Mapping controls to lift the shadows slider and pull down highlights, then confirm the midtone slider has not flattened the contrast, and export the corrected file.

## FAQ

### Does Color Projects 7 work as a plugin inside Photoshop or Lightroom?

It runs as a standalone Windows application. It reads and writes standard JPEG and TIFF files, so you can round-trip an image from another editor by exporting from it, grading in Color Projects 7, and reopening the result.

### Which RAW formats does it read?

Support depends on the camera model and the version of the bundled RAW engine, so newer bodies may not be recognized immediately on release. If a file will not open, convert it to TIFF in your camera maker's software first and grade that.

### Can I keep my own presets between projects?

Yes. Saving a combination of preset, intensity, selective correction and texture stores it as a custom preset in your user profile, so it is available the next time you open the program.

### Will grading change the original file?

No. Edits are applied to a working copy in memory and written to a new file when you export, so the source photo on disk stays as it was.

## Notes

Franzis Color Projects 7 is a commercial product of Franzis Verlag GmbH. Windows is a trademark of Microsoft Corporation. Camera brand and file format names mentioned here belong to their respective owners.