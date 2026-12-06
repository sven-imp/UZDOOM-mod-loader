# UZDOOM-mod-loader
Simple GTK mod loader for UZDoom.

## Supported platforms

- Linux
- Windows (requires GTK 3 runtime)

## Usage

1. Select the UZDoom executable (`uzdoom`, `UZDoom.exe`, or an AppImage).
2. Select an IWAD file.
3. Add one or more mod files using the file picker, or enter paths separated by `;`.
4. Click **Launch UZDoom**.

On Linux, the loader adds the owner execute bit to a selected executable if it is missing.
