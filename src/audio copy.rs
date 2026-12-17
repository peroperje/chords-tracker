use crate::chord::ChordDetector;
//pub fn start_audio_thread(tx: Sender<String>) {
pub fn start_audio_thread() {
    println!("start audio");
    // use pitch_detection::detector::PitchDetector;
    // use pitch_detection::detector::mcleod::McLeodDetector;
    use std::io::Read;
    use std::process::{Command, Stdio};
    std::thread::spawn(move || {
        let sample_rate: usize = 44100;
        const WINDOW_SIZE: usize = 8192;
        const PADDING: usize = WINDOW_SIZE / 2;

        let mut detector = ChordDetector::new(sample_rate, WINDOW_SIZE);
        let mut last_printed = String::new();

        let sink_output = Command::new("pactl")
            .args(["get-default-sink"])
            .output()
            .expect("Neuspešno pokretanje pactl");

        let default_sink = String::from_utf8_lossy(&sink_output.stdout)
            .trim()
            .to_string();
        let monitor_device = format!("{}.monitor", default_sink);

        // Starting sys `parec`
        let mut child = Command::new("parec")
            .args([
                "--format=float32le", // 32-bitni float (little-endian), isti kao u cpal-u
                "--channels=1",       // Mono zvuk (dovoljan za gitaru)
                "--rate=44100",       // Sample rate
                "--latency-msec=20",  // Niska latencija da štimer ne kasni
                "--device",
                &monitor_device,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("Error: the command `parec` doesn't exist");

        let mut stdout = child.stdout.take().expect("Can't open stdout");

        // let mut detector = McLeodDetector::new(WINDOW_SIZE, PADDING);
        let mut sample_buffer: Vec<f32> = Vec::with_capacity(WINDOW_SIZE);

        // Bafer za čitanje sirovih bajtova (1024 odbirka * 4 bajta po f32)
        let mut raw_bytes = [0u8; 8192];

        while let Ok(bytes_read) = stdout.read(&mut raw_bytes) {
            if bytes_read == 0 {
                break; // Strim je prekinut
            }

            // Svaka 4 bajta pretvaramo u jedan f32 odbirak
            for chunk in raw_bytes[..bytes_read].chunks_exact(4) {
                let sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                sample_buffer.push(sample);

                if sample_buffer.len() >= WINDOW_SIZE {
                    let rms = (sample_buffer.iter().map(|s| s * s).sum::<f32>()
                        / WINDOW_SIZE as f32)
                        .sqrt();

                    if rms > 0.005 {
                        // Prag tišine (slobodno smanji ako je YouTube tih)
                        if let Some(chord) = detector.detect(&sample_buffer) {
                            // Ispisuj samo kada se akord promeni da ne zatrpava konzolu
                            if chord != last_printed {
                                println!("Akord: {}", chord);
                                last_printed = chord;
                            }
                        }
                    } else if !last_printed.is_empty() {
                        println!("Tišina...");
                        last_printed.clear();
                    }

                    sample_buffer.drain(0..WINDOW_SIZE / 4);
                }
            }
        }

        // Gasimo `parec` proces ako nit izađe iz petlje
        let _ = child.kill();
    });
}
