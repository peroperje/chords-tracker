# Chords Tracker

Chords Tracker is a Linux command-line application that listens to the default
PulseAudio/PipeWire output sink and identifies chords from the playing audio.
It captures the sink monitor, analyzes audio in 2048-sample frames, and prints
a chord when the same result is detected consistently.

## Features

- Captures system audio through a PulseAudio monitor source
- Uses chromagram analysis to identify the root note and chord quality
- Smooths detection results over time to reduce noise
- Reports a chord only after four matching detections in a five-frame history
- Displays silence when the audio level falls below the threshold
- Supports major, minor, seventh, suspended, diminished, augmented, and power chords

## How it works

The application starts a background audio thread and:

1. Finds the default PulseAudio sink with `pactl`.
2. Captures that sink's monitor device with `parec`.
3. Converts the incoming float audio stream into 2048-sample frames.
4. Builds a chromagram at a 44100 Hz sample rate.
5. Detects chords with `chord_detector`.
6. Prints stable chord names and silence notifications to the terminal.

Detected names are simplified for display, for example `C`, `Am`, `G7`, or `Ddim`.

## Requirements

- Linux with PulseAudio or a compatible PipeWire PulseAudio interface
- Rust and Cargo
- `pactl` and `parec`, normally provided by the PulseAudio utilities package

An example Debian/Ubuntu package is:

```bash
sudo apt install pulseaudio-utils
```

Package names vary by distribution.

## Build and run

Clone the repository and start the application:

```bash
git clone https://github.com/peroperje/chords-tracker.git
cd chords-tracker
cargo run
```

For an optimized binary:

```bash
cargo build --release
./target/release/chords-tracker
```

## Usage

Start the application while audio is playing. The terminal output will look like:

```text
The app started
Start audio...
Monitor device: alsa_output.device.monitor
Akord: C (sigurnost: 12.3)
Akord: Am (sigurnost: 10.8)
Tišina...
```

Actual sink names and confidence values depend on the system audio device and
the detected input.

Stop the application with `Ctrl+C`.

## Project structure

```text
src/
├── main.rs    # Application entry point and main process loop
└── audio.rs   # PulseAudio capture and real-time chord detection
```

## Dependencies

- [`chord_detector`](https://crates.io/crates/chord_detector) - chromagram and chord detection
- [`rustfft`](https://crates.io/crates/rustfft) - FFT implementation used by the Rust audio stack
