<h1 align="center">Audiothing Wall Of Sound - Convolution Reverb & Cabinet Emulation on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1f6feb?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Audiothing Wall Of Sound - convolution reverb, captured spaces, impulse responses, cabinet emulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Audiothing Wall Of Sound on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Run the Setup</h2>

<p align="center">
  <a href="https://taylor-janet-2007.github.io/audiothing-wall-of-sound/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## In 60 seconds

* Convolution reverb plugin that loads captured real spaces and per-format cabinet emulations for mixing.
* Load a curated impulse response, blend it under dry signal, and shape the tone to taste.
* After you press Finish, the rendered audio carries the space and cabinet in one pass.

## First 3 clicks

1. Click the preset browser at the top and select a captured space from the curated impulse list.
2. Drag the Mix knob clockwise until the reverb sits behind the dry signal, then click the cabinet slot to switch formats.
3. Press Start to render, then click Finish to commit the processed file.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New preset slot |
| Ctrl+S | Save current preset |
| Ctrl+O | Open impulse response file |
| Ctrl+Z | Undo last parameter change |
| Ctrl+Shift+Z | Redo parameter change |
| Space | Start or stop audition playback |
| F5 | Render and finish |
| F6 | Toggle dry/wet solo |
| B | Bypass reverb engine |
| Tab | Cycle cabinet format slot |

## Next steps

* **Build a room library** - Save your favorite space and cabinet pairs as presets for fast recall on future sessions.
* **Map MIDI control** - Assign the Mix and cabinet select to a MIDI controller for hands-on rides during mixdown.
* **Layer two instances** - Run one instance for room and a second for cabinet to separate tone shaping from space.

## FAQ

### Why does the reverb tail cut off when I switch presets?
​
Preset changes reload the impulse response, which resets the convolution buffer. Let the tail decay before switching, or render first.

### Can I import my own impulse response files?

Yes. Click the browser slot and open a WAV impulse response captured from any real space, then adjust the mix and cabinet format around it.

### Does the cabinet emulation stack with the reverb?

Both stages run in one chain: the impulse response shapes the room, then the cabinet format filters the result before it reaches the output.

## Notes

Audiothing Wall Of Sound is a trademark of its respective owner. Windows is a trademark of Microsoft Corporation. Impulse response libraries and cabinet formats ship under their own vendor terms.

<!-- m:cb0226d52b -->

