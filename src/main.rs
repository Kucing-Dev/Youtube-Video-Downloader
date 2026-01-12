use std::env;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <youtube_url> [--audio]", args[0]);
        return;
    }

    let url = &args[1];
    let audio_only = args.iter().any(|a| a == "--audio");

    let mut cmd = Command::new("yt-dlp");
    cmd.arg(url);

    if audio_only {
        cmd.arg("-x")
            .arg("--audio-format")
            .arg("mp3");
    } else {
        cmd.arg("-f")
            .arg("best");
    }

    println!("[*] Menjalankan yt-dlp...");
    let status = cmd.status().expect("Gagal menjalankan yt-dlp");

    if status.success() {
        println!("[✓] Download selesai");
    } else {
        eprintln!("[✗] Download gagal");
    }
}
