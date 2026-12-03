<h1 align="center">Esko Studio 24 - Packaging Design and Prepress Suite on Windows 10/11</h1>

<p align="center"><i>A desktop workspace for structural design, artwork editing, and prepress output in the label and carton world. It is the kind of tool that sits between a designer's laptop and a production press, and it tends to be used by packaging engineers, prepress operators, and converters who need the dieline to match the artwork exactly.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-44cc11?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Esko Studio 24 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://skyloud5968.github.io/esko-studio-24/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Esko Studio 24

Esko Studio 24 is a packaging design and prepress suite from Esko, a vendor long associated with the graphics industry. It bundles structural design for folding cartons and labels alongside artwork editing, 3D visualisation, and output preparation, so a single environment can carry a job from a flat dieline through to a print-ready file. What separates it from general-purpose vector editors is that the structural, artwork, and output stages share the same document, so a change to the die shape propagates through the artwork and the 3D preview.

The program is built for the realities of packaging work on Windows, which means it expects PDF, Adobe Illustrator, and Esko-native file formats, and it cares about things like bleed, ink coverage, and press-ready separation. It usually sits alongside Adobe Creative Cloud rather than replacing it, and it is often the tool that receives a finished Illustrator file, applies the dieline, and prepares it for a specific press or cutter.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, 21H2) | Windows 11 (64-bit, current release) |
| CPU | Intel Core i5 or AMD Ryzen 5 | Intel Core i7 or AMD Ryzen 7, 8 cores or more |
| RAM | 16 GB | 32 GB or more |
| GPU | DirectX 11 compatible, 2 GB VRAM | Dedicated GPU, 4 GB VRAM or more, for 3D |
| Storage | 50 GB free on an SSD | 250 GB SSD, separate scratch disk recommended |
| Network | Internet for activation | Licensed server access for shared libraries |

## What It Does

* Designs structural dielines for folding cartons, labels, and corrugated packaging.
* Edits artwork on top of the dieline so the print and the cut shape stay aligned.
* Renders a live 3D preview of the finished package as it will fold and sit on shelf.
* Prepares output files with correct bleed, separations, and trapping for the target press.
* Checks incoming PDFs for common prepress problems before they reach the plate.
* Manages ink and colour libraries across a job so brand colours stay consistent.
* Imports and exports industry formats including PDF, Illustrator, and Esko-native files.

## Why It's Useful

Anyone who has tried to lay out a carton dieline in a general vector editor knows the pain: the die line drifts, the bleed is wrong, and the 3D preview is a separate tool that never quite matches. Esko Studio 24 keeps the structural and artwork layers in one document, so when the die shape changes, the artwork and the 3D view follow. That alone removes a whole class of "why doesn't the mock-up match the proof" conversations.

Prepress is where small mistakes become expensive. A trapped file with the wrong ink coverage can waste a press run, and a missing bleed can turn into a visible white edge on a folded carton. The suite's output preparation catches these problems before the file leaves the studio, which is the difference between a reprint and a shipped job.

For teams already working in Adobe Illustrator, Studio 24 is often the bridge between the design department and the production floor. Designers keep the tools they know, and the prepress team gets a file that is structurally sound and press-ready.

## Getting Started

1. Run the installer from the download package, accept the licence terms, and choose the default install path on your system drive.
2. Launch Esko Studio 24 from the Start menu and sign in with your Esko account or activate using the licence key provided by your reseller.
3. Open Settings > General and set the Default Units to millimetres and the Scratch Folder to a fast local drive.
4. Open File > New and choose the Folding Carton template that matches your job, then draw or import the dieline.
5. Place an artwork file onto the dieline layer and switch to the 3D view to confirm the fold and print alignment.
6. Run File > Preflight on the document and review the report before exporting your first PDF.

## Common Tasks

**Build a carton dieline from scratch.** Open File > New, pick the Folding Carton category, and choose a base style such as a reverse tuck end. Adjust the dimensions in the Properties panel and the dieline redraws automatically.

**Place artwork onto an existing dieline.** Import the dieline or open a job file, then use File > Place to drop an Illustrator or PDF file onto the artwork layer. Use the alignment tools to snap the artwork to the dieline edges.

**Check a file before sending it to press.** Open the job and run File > Preflight, which scans for missing bleed, low-resolution images, and RGB content. Review the report, fix flagged items, and re-run until the report is clean.

**Export a press-ready PDF.** Choose File > Export > PDF and select the output preset that matches your press or converter. Confirm the bleed, marks, and separation settings in the export dialog, then save.

## FAQ

### Can Esko Studio 24 open Illustrator files directly?
Yes. It imports Adobe Illustrator files as artwork layers, which means you can keep designing in Illustrator and bring the result into Studio 24 for structural and prepress work.

### Does the 3D view update when I change the dieline?
Yes. The 3D preview is tied to the structural layer, so any change to the die shape or fold lines is reflected in the rendered package.

### Can I share job files with a converter who does not have Studio 24?
Yes. You can export a press-ready PDF with the dieline, artwork, and separations embedded, which most prepress workflows can open without the native application.

### Does it work with Esko's Automation Engine?
Yes. Jobs prepared in Studio 24 can be handed off to Automation Engine for batch processing, which is common in larger converter environments.

## Notes

Esko Studio 24 is a commercial product of Esko. Windows is a trademark of Microsoft. Adobe and Illustrator are trademarks of Adobe. Feature names and file formats mentioned here belong to their respective owners.