<h1 align="center">Vectric Vcarve Pro - CNC Toolpath and G-code Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat&labelColor=555" alt="Version 2026"></p>
​
<p align="center"><i>Vectric Vcarve Pro - CNC toolpaths, V-carving, vector artwork, G-code export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vectric Vcarve Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Quick Setup for Windows</h2>

<p align="center">
  <a href="https://jeremybhatt.github.io/vectric-vcarve-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vectric Vcarve Pro

Vectric Vcarve Pro is a Windows desktop application from Vectric Ltd. for building 2D and 3D CNC toolpaths from vector artwork, previewing cuts, and exporting machine-ready G-code.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU | DirectX 11 capable, 1 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 2 GB free space | SSD with 10 GB free space |
| Import formats | DXF, EPS, SVG, PDF, STL | Same plus BMP/JPG artwork for tracing |

## Recipes

### Recipe 1: Import an SVG and set the job size
​
Bring a vector logo into a new project sized to your material.

1. Click **File > New**, then set width, height, and thickness in the **Job Setup** dialog.
2. Choose **File > Import > Import Vectors**, pick your SVG, and click **Open**.
3. Select the imported group, then use **Transform > Scale** to fit the material.
4. Check the drawing in the **2D View** and move it with the arrow keys.

**Gotcha:** An SVG imported at the wrong scale usually carries a unit mismatch, so confirm the drawing units in Job Setup before scaling.

### Recipe 2: Create a V-carve toolpath for lettering

Cut engraved text with a V-bit between the vector outlines.

1. Draw or import text, select it, and click the **V-Carve / Engraving Toolpath** icon.
2. In the toolpath panel, choose your V-bit from the tool database.
3. Set **Flat Depth** if you want a bounded carve, then set pass depth.
4. Click **Calculate** and preview the result in the **3D View**.

**Gotcha:** Overlapping or self-intersecting vectors cause V-carve errors, so run **Edit > Select All Open Vectors** to find and close gaps first.

### Recipe 3: Generate a profile cut with tabs

Cut a part free while leaving tabs to hold it in place.

1. Select the outer vector and open the **Profile Toolpath** panel.
2. Choose **Outside** offset and select a straight or downcut end mill.
3. Enable **Add Tabs**, then set tab length, thickness, and count.
4. Set cut depth slightly past material thickness and click **Calculate**.

**Gotcha:** Tabs placed on sharp corners can break off early, so position them along straight edges instead.

### Recipe 4: Machine a 3D relief from an STL

Import a 3D model and rough plus finish it in two passes.

1. Use **File > Import > Import 3D Model** and pick your STL file.
2. Position and scale the model inside the material block in **Job Setup**.
3. Create a **3D Roughing Toolpath** with a larger end mill and coarse stepover.
4. Add a **3D Finishing Toolpath** with a ball nose bit and fine stepover.

**Gotcha:** A finishing pass with too large a stepover leaves visible scallops, so keep stepover at 8 to 12 percent of the ball nose diameter.

### Recipe 5: Export G-code for your controller

Save a toolpath set as machine-ready code in a post processor format.

1. Click **Toolpaths > Save Toolpaths** or use the **Save** icon in the toolpath list.
2. Select the machine post processor that matches your controller.
3. Choose whether to save all toolpaths or only visible ones.
4. Name the file and click **Save** to write the G-code.

**Gotcha:** Selecting the wrong post processor produces code your controller will not run, so verify the exact machine name before saving.

### Recipe 6: Trace a bitmap into editable vectors

Convert scanned artwork or a photo into cuttable vector contours.

1. Import the bitmap with **File > Import > Import Bitmap**.
2. Select the image and click **Trace Bitmap** in the drawing tools.
3. Adjust threshold and corner fit, then click **Preview**.
4. Click **Apply** to create vectors, then delete the source bitmap.

**Gotcha:** Traced bitmaps often create hundreds of stray nodes, so use **Edit > Join Open Vectors** and node reduction before toolpathing.

## FAQ

### How do I move a toolpath to a different machine post processor?

Reopen the toolpath, then use the post processor dropdown in the save dialog, or reset the default under **File > Options > Toolpath Defaults**.

### Can I nest multiple parts on one sheet?

Yes. Select the vectors and use the **Nesting** tool to pack them within the sheet boundary before generating toolpaths.

### What is the difference between a 3D roughing and finishing toolpath?

Roughing removes bulk material with a flat or larger bit, while finishing creates the final surface with a ball nose and fine stepover.

### How do I set the Z zero position for my job?

In **Job Setup**, choose the Z zero reference as the material top or the machine bed so it matches how you touch off on the controller.

## Notes

Vectric and Vcarve Pro are trademarks of Vectric Ltd. This page describes the Windows application and does not represent the vendor. Feature availability and menu names may differ between software versions.

<!-- m:27082c7964 -->

