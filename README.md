<h1 align="center">Vector35 Binary Ninja - Multi-Architecture Reverse Engineering Workbench for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-4c9a2a?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Vector35 Binary Ninja - binary analysis, decompiler, disassembly, headless automation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vector35 Binary Ninja on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Download and Install</h2>

<p align="center">
  <a href="https://bird-open-build-79.github.io/vector35-binary-ninja/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vector35 Binary Ninja

Vector35 Binary Ninja is a reverse engineering and binary analysis platform from Vector 35 Inc. It combines multi-architecture disassembly, a decompiler with language support, and headless automation APIs for inspecting compiled executables and firmware on Windows desktop.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core x86-64 | Quad-core x86-64 or better |
| RAM | 8 GB | 16 GB or more for large binaries |
| GPU | Not required | Not required |
| Storage | 1 GB free for install and caches | SSD with 10 GB free for analysis databases |
| Product | Binary Ninja Personal license | Commercial or Ultimate license with decompiler and headless API access |

## Recipes

### Recipe 1: Load a PE and jump to the entry point

Open a Windows executable and land at its real entry so you can trace startup logic.

1. Choose File > Open and select the target `.exe` or `.dll`.
2. Accept the architecture and platform guess in the load dialog, or override it manually.
3. Press `g`, type `EntryPoint`, and confirm to navigate to the symbol.
4. Switch to the Graph view to follow the initial basic block.

**Gotcha:** Packed or obfuscated PEs may resolve the entry point into a stub, so verify the section header before trusting the address.

### Recipe 2: Decompile a function and rename its variables

Turn a selected function into readable C-like pseudocode and label unknowns.

1. Right-click a function in the Symbols list and choose Decompile.
2. In the decompiler pane, right-click a variable and choose Rename Symbol.
3. Apply the same rename to arguments and locals to match the calling convention.
4. Press `Ctrl+S` to save the analysis database with your edits.

**Gotcha:** Renames only persist if the analysis database is saved, so close without saving and you lose every annotation.

### Recipe 3: Cross-reference a string to its callers

Trace which functions reference a suspicious string such as a registry key or URL.

1. Open the Strings view from the sidebar and filter on your target string.
2. Double-click the string to jump to its data address.
3. Open the Cross References panel to list every referencing instruction.
4. Click a reference to land on the caller and inspect the surrounding block.

**Gotcha:** Compiler string pooling can merge literals, so a cross-reference may point to a shared constant used elsewhere.

### Recipe 4: Diff two firmware images by function
​
Compare an old and new build to isolate changed routines in embedded targets.
​
1. Load both firmware files with File > Open and set the correct base address for each.
2. Open the Diff view and select the two binaries as left and right.
3. Match functions by symbol or by similarity, then filter to only changed entries.
4. Decompile a changed function side by side to see what shifted.

**Gotcha:** Firmware loaded at the wrong base address will fail to match, so confirm load addresses before diffing.

### Recipe 5: Write a headless script to patch and export

Automate renaming and exporting of analysis results without the GUI.

1. Create a Python script that imports `binaryninja` and opens the target with `load()`.
2. Iterate functions, apply `symbol.name` updates, and call `binary_view.save_auto_snapshot()`.
3. Export a JSON summary of symbols and basic block counts to disk.
4. Run it via `binaryninja-python your_script.py` from a terminal.

**Gotcha:** The headless API requires a license tier that includes it, and closing the view without saving drops script edits.

### Recipe 6: Locate a virtual call and resolve its targets

Find indirect calls through vtables to map polymorphic dispatch.

1. In the disassembly, select the `call qword [reg+offset]` instruction.
2. Right-click and choose Resolve Indirect Call to inspect candidate targets.
3. Open the data cross-references on the vtable to enumerate implementers.
4. Rename each resolved target to identify the concrete method.

**Gotcha:** Statically constructed vtables in C++ may not resolve until the constructor runs, so some slots stay anonymous.

## FAQ

### How do I move my Binary Ninja license between Windows machines?

Open the license management dialog in the application, deactivate the current machine, then activate on the target machine using the same key. Headless seats count separately from GUI seats, so check your tier before transferring.

### Can Binary Ninja analyze non-PE formats like ELF or Mach-O on Windows?

Yes. The loader recognizes ELF, Mach-O, raw firmware, and many embedded formats regardless of host OS. Set the base address and architecture manually when the loader cannot infer them.

### Where does Binary Ninja store analysis databases for opened files?

By default databases live in the user data directory alongside the binary, or in a configured project folder. Check Settings > Project to see or change the path, and save snapshots before heavy edits.

### How do I install or update plugins for Binary Ninja?

Open the Plugin Manager from the menu, browse the repository list, and install or update entries in place. Some plugins require a restart, and a mismatched API version will show as disabled until updated.
​
## Notes

Binary Ninja is a commercial product of Vector 35 Inc. Windows, PE, and related format names are used descriptively and remain the property of their respective owners. Feature availability and licensing terms depend on the edition and version you run.

<!-- m:1ccf79cd58 -->
