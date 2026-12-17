use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc::Sender};

use crate::config::{AudioConfig, ChordReading};
use chord_detector::{ChordDetector, Chromagram};

fn format_clean_chord(root: &str, quality: &str, simplify: bool) -> String {
    let clean_root = root.replace("s", "#");

    if simplify {
        match quality {
            "Minor" | "MinorSeventh" | "Diminished" => format!("{}m", clean_root),
            "DominantSeventh" => format!("{}7", clean_root),
            _ => clean_root,
        }
    } else {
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

pub fn start_audio_thread(tx: Sender<ChordReading>, config: Arc<Mutex<AudioConfig>>) {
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

        let mut stdout = child.stdout.take().expect("Neuspešno otvaranje stdout-a");

        let mut chroma = Chromagram::builder()
            .frame_size(FRAME_SIZE)
            .sampling_rate(sample_rate)
            .build()
            .expect("Greška pri kreiranju Chromagram-a");

        let mut current_bleed = 0.25;
        let mut detector = ChordDetector::builder().bleed(current_bleed).build();

        let mut sample_buffer: Vec<f32> = Vec::with_capacity(FRAME_SIZE);
        let mut raw_bytes = [0u8; 4096];

        let mut smooth_chroma = [0.0f32; 12];
        let mut history: Vec<String> = Vec::with_capacity(6);
        let mut last_sent = String::new();

        while let Ok(bytes_read) = stdout.read(&mut raw_bytes) {
            if bytes_read == 0 {
                break;
            }

            for chunk in raw_bytes[..bytes_read].chunks_exact(4) {
                let sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                sample_buffer.push(sample);

                if sample_buffer.len() == FRAME_SIZE {
                    // Čitamo trenutna podešavanja iz UI-a
                    let cfg = config.lock().unwrap().clone();

                    // Ako je korisnik pomerio bleed klizač, osveži detektor
                    if (cfg.bleed - current_bleed).abs() > f32::EPSILON {
                        current_bleed = cfg.bleed;
                        detector = ChordDetector::builder().bleed(current_bleed).build();
                    }

                    let rms = (sample_buffer.iter().map(|s| s * s).sum::<f32>()
                        / FRAME_SIZE as f32)
                        .sqrt();

                    if rms > 0.005 {
                        if let Ok(Some(chroma_bins)) = chroma.next(&sample_buffer) {
                            for i in 0..12 {
                                smooth_chroma[i] = cfg.alpha * chroma_bins[i]
                                    + (1.0 - cfg.alpha) * smooth_chroma[i];
                            }

                            if let Ok(chord) = detector.detect_chord(&smooth_chroma) {
                                let root_str = format!("{:?}", chord.root);
                                let quality_str = format!("{:?}", chord.quality);
                                let chord_name =
                                    format_clean_chord(&root_str, &quality_str, cfg.simplify);

                                if chord.confidence > cfg.confidence_threshold {
                                    history.push(chord_name.clone());
                                    if history.len() > 6 {
                                        history.remove(0);
                                    }

                                    let count =
                                        history.iter().filter(|&c| c == &chord_name).count();
                                    if count >= 4 && chord_name != last_sent {
                                        let _ = tx.send(ChordReading {
                                            chord_name: chord_name.clone(),
                                            confidence: chord.confidence,
                                            is_active: true,
                                        });
                                        last_sent = chord_name;
                                    }
                                } else if !last_sent.is_empty() {
                                    // Šaljemo trenutni confidence da klizač ima referencu, ali zadržavamo stari akord
                                    let _ = tx.send(ChordReading {
                                        chord_name: last_sent.clone(),
                                        confidence: chord.confidence,
                                        is_active: true,
                                    });
                                }
                            }
                        }
                    } else if !last_sent.is_empty() {
                        let _ = tx.send(ChordReading::default());
                        last_sent.clear();
                        history.clear();
                        smooth_chroma = [0.0f32; 12];
                    }

                    sample_buffer.clear();
                }
            }
        }

        let _ = child.kill();
    });
}
