use std::io::Read;
use std::process::{Command, Stdio};

use chord_detector::{ChordDetector, Chromagram};

fn format_clean_chord(root: &str, quality: &str, simplify: bool) -> String {
    let clean_root = root.replace("s", "#"); // "Fs" -> "F#"

    if simplify {
        // Rhythm mod: takes note from solo to base chord
        match quality {
            "Minor" | "MinorSeventh" | "Diminished" => format!("{}m", clean_root),
            "DominantSeventh" => format!("{}7", clean_root),
            _ => clean_root, // Major, MajorSeventh, SuspendedSecond, SuspendedFourth, PowerFifth -> clean Major
        }
    } else {
        // Detailed mod
        match quality {
            "Major" | "PowerFifth" => clean_root,
            "Minor" => format!("{}m", clean_root),
            "DominantSeventh" => format!("{}7", clean_root),
            "MajorSeventh" => format!("{}maj7", clean_root),
            "MinorSeventh" => format!("{}m7", clean_root),
            "SuspendedSecond" => format!("{}sus2", clean_root),
            "SuspendedFourth" => format!("{}sus4", clean_root),
            "Diminished" => format!("{}dim", clean_root),
            "Augmented" => format!("{}aug", clean_root),
            _ => format!("{} {}", clean_root, quality),
        }
    }
}

pub fn start_audio_thread() {
    println!("Start audio...");

    std::thread::spawn(move || {
        let sample_rate: usize = 44100;
        const FRAME_SIZE: usize = 2048;

        let sink_output = Command::new("pactl")
            .args(["get-default-sink"])
            .output()
            .expect("Neuspešno pokretanje pactl");

        let default_sink = String::from_utf8_lossy(&sink_output.stdout)
            .trim()
            .to_string();
        let monitor_device = format!("{}.monitor", default_sink);

        let mut child = Command::new("parec")
            .args([
                "--format=float32le",
                "--channels=1",
                "--rate=44100",
                "--latency-msec=20",
                "--device",
                &monitor_device,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("Greška: komanda `parec` ne postoji");

        let mut stdout = child.stdout.take().expect("Can't open stdout");

        let mut chroma = Chromagram::builder()
            .frame_size(FRAME_SIZE)
            .sampling_rate(sample_rate)
            .build()
            .expect("Greška pri kreiranju Chromagram-a");

        let mut detector = ChordDetector::builder().bleed(0.15).build();

        let mut sample_buffer: Vec<f32> = Vec::with_capacity(FRAME_SIZE);
        let mut raw_bytes = [0u8; 4096];

        println!("Monitor device: {}", monitor_device);

        let mut smooth_chroma = [0.0f32; 12];
        let alpha: f32 = 0.25;
        let mut history: Vec<String> = Vec::with_capacity(5);
        let mut last_printed = String::new();

        while let Ok(bytes_read) = stdout.read(&mut raw_bytes) {
            if bytes_read == 0 {
                break;
            }

            for chunk in raw_bytes[..bytes_read].chunks_exact(4) {
                let sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                sample_buffer.push(sample);

                if sample_buffer.len() == FRAME_SIZE {
                    let rms = (sample_buffer.iter().map(|s| s * s).sum::<f32>()
                        / FRAME_SIZE as f32)
                        .sqrt();

                    if rms > 0.005 {
                        if let Ok(Some(chroma_bins)) = chroma.next(&sample_buffer) {
                            for i in 0..12 {
                                smooth_chroma[i] =
                                    alpha * chroma_bins[i] + (1.0 - alpha) * smooth_chroma[i];
                            }

                            if let Ok(chord) = detector.detect_chord(&smooth_chroma) {
                                if chord.confidence > 8.0 {
                                    let root_str = format!("{:?}", chord.root);
                                    let quality_str = format!("{:?}", chord.quality);
                                    let chord_name =
                                        format_clean_chord(&root_str, &quality_str, true);

                                    history.push(chord_name.clone());
                                    if history.len() > 5 {
                                        history.remove(0);
                                    }

                                    let count =
                                        history.iter().filter(|&c| c == &chord_name).count();
                                    if count >= 4 && chord_name != last_printed {
                                        println!(
                                            "Akord: {} (sigurnost: {:.1})",
                                            chord_name, chord.confidence
                                        );
                                        last_printed = chord_name;
                                    }
                                }
                            }
                        }
                    } else if !last_printed.is_empty() {
                        println!("Tišina...");
                        last_printed.clear();
                        history.clear();
                        smooth_chroma = [0.0f32; 12]; // Reset avg in silent
                    }

                    sample_buffer.clear();
                }
            }
        }

        let _ = child.kill();
    });
}
