<p align="center">
  <img src="assets/logo.png" width="112" alt="Flip Clock Timer logo">
</p>

<h1 align="center">Flip Clock Timer &amp; Stopwatch</h1>

<p align="center">
  A minimal <b>fullscreen flip clock countdown timer and stopwatch</b> for Windows that actually looks good.<br>
  Smooth 3D flip animation, big robotic digits, and nothing else on your screen.
</p>

<p align="center">
  <img src="docs/fullscreen.png" alt="Flip clock countdown timer running fullscreen on Windows" width="900">
</p>

## Features

- **Countdown timer** up to 99:59:59, with one-click presets for 25 minutes (Pomodoro), 1 hour and 2 hours
- **Stopwatch** too: just press `M` to switch
- **Real flip clock animation**: the cards fold down in 3D with shading and shadows, like an old split-flap clock
- **Distraction-free fullscreen**: the buttons, labels and mouse cursor fade away after a moment, so it's just you and the timer. Move the mouse and they come back.
- **Always accurate**: it keeps exact time even when minimized or when your PC is busy
- **Super light**: one small ~3.5 MB `.exe`. No installer, no internet, no tracking, and it barely uses your CPU.
- Perfect as a **desk clock, study timer, exam timer, presentation timer, workout timer or stream overlay**

<p align="center">
  <img src="docs/flip.gif" alt="Split-flap flip clock animation" width="560">
</p>

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Space` | Start / pause |
| `T` | Set the countdown time |
| `R` | Reset |
| `M` | Switch between countdown timer and stopwatch |
| `F` or `F11` | Toggle fullscreen |
| `Esc` | Close the Set Timer dialog, or leave fullscreen |

## Screenshots

| Window mode | Set the timer |
| --- | --- |
| ![Flip clock timer in a window with controls](docs/windowed.png) | ![Set Timer dialog with hour, minute and second fields](docs/set-timer.png) |

## Build from source

You need [Rust](https://rustup.rs). Then:

```sh
git clone https://github.com/quisermate-code/flip-clock-timer
cd flip-clock-timer
cargo build --release
```

The app is `target/release/flip-timer.exe`. Make a desktop shortcut to it and use `assets/icon.ico` as the icon if you like.

It is a single Rust file ([`src/main.rs`](src/main.rs), about 300 lines) built on [egui / eframe](https://github.com/emilk/egui). The digits are drawn from code, not a font, and the only files it embeds are a small icon. It is made for Windows. It should also build on Linux and macOS, where it falls back to the standard fullscreen mode, but that is untested.

## How it stays smooth

- It sleeps until the next second ticks instead of redrawing all the time.
- On Windows, fullscreen is a borderless window one pixel taller than the screen. That keeps Windows from switching display modes, which is what normally makes OpenGL apps freeze for up to a second when entering or leaving fullscreen.
- Closing the app ends the process right away instead of waiting for the graphics driver's slow shutdown.

## License

[MIT](LICENSE)
