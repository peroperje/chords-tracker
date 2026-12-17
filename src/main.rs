mod audio;
use std::thread;
use std::time::Duration;

fn main() {
    println!("The app started");

    audio::start_audio_thread();
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}
