use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::path::Path;

fn main() -> io::Result<()> {
    // --- [0] PATH 설정 (로컬 바이너리 경로 추가) ---
    let home = std::env::var("HOME").expect("HOME env not found");
    let local_bin = format!("{}/.local/bin", home);
    let current_path = std::env::var("PATH").unwrap_or_default();
    unsafe {
        std::env::set_var("PATH", format!("{}:{}", local_bin, current_path));
    }

    // --- [1] 경로 및 환경 설정 ---
    let raw_dir = format!("{}/factory_raw", home);
    let processed_dir = format!("{}/factory_processed", home);
    let logo_img = format!("{}/logo_reels.png", home);
    let font_path = "/usr/share/fonts/truetype/nanum/NanumGothicBold.ttf";

    // 폴더 생성
    std::fs::create_dir_all(&raw_dir)?;
    std::fs::create_dir_all(&processed_dir)?;

    // --- [2] 명령행 인자 처리 ---
    let args: Vec<String> = std::env::args().collect();
    
    let mut video_url = String::new();
    let mut local_path = String::new();
    let mut top_text = String::new();
    let mut bottom_text = String::new();

    // 간단한 인자 파싱 (인자가 있으면 인자 우선, 없으면 대화형)
    if args.len() > 1 {
        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--url" => { video_url = args[i+1].clone(); i += 2; }
                "--path" => { local_path = args[i+1].clone(); i += 2; }
                "--top" => { top_text = args[i+1].clone(); i += 2; }
                "--bottom" => { bottom_text = args[i+1].clone(); i += 2; }
                _ => { i += 1; }
            }
        }
    } else {
        println!("==========================================");
        println!("   Andy AI Reels Factory - Pro Mode");
        println!("==========================================");
        video_url = input("Video URL (Enter to skip): ");
        if video_url.is_empty() {
            local_path = input("Local File Path: ");
        }
        top_text = input("Top Text: ");
        bottom_text = input("Bottom Text: ");
    }

    // 검증: URL과 경로가 둘 다 있거나 둘 다 없는 경우 처리
    if !video_url.is_empty() && !local_path.is_empty() {
        println!("Error: URL과 로컬 경로를 동시에 사용할 수 없습니다. 하나만 입력하세요.");
        std::process::exit(1);
    }
    if video_url.is_empty() && local_path.is_empty() {
        println!("Error: Video URL 또는 로컬 경로 중 하나는 반드시 필요합니다.");
        std::process::exit(1);
    }

    let raw_file: String;
    let file_base_name: String;

    if !video_url.is_empty() {
        // --- [3] Step 1: Download (yt-dlp) ---
        print!("Processing Step 1 (Download)... ");
        io::stdout().flush()?;

        let name_output = Command::new("yt-dlp")
            .args(&[
                "--get-filename",
                "-o",
                "%(upload_date)s_%(title)s.mp4",
                &video_url,
            ])
            .output()?;
        file_base_name = String::from_utf8_lossy(&name_output.stdout)
            .trim()
            .to_string();

        let download_status = Command::new("yt-dlp")
            .args(&[
                "-P",
                &raw_dir,
                "-f",
                "bestvideo+bestaudio/best",
                "--merge-output-format",
                "mp4",
                "-o",
                "%(upload_date)s_%(title)s.mp4",
                &video_url,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;

        if !download_status.success() {
            println!("Failed.");
            std::process::exit(1);
        }
        println!("Done.");
        raw_file = format!("{}/{}", raw_dir, file_base_name);
    } else {
        // 로컬 경로 사용
        if !Path::new(&local_path).exists() {
            println!("Error: 지정한 로컬 파일이 존재하지 않습니다: {}", local_path);
            std::process::exit(1);
        }
        raw_file = local_path.clone();
        file_base_name = Path::new(&local_path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        println!("Using Local File: {}", raw_file);
    }

    let out_file = format!("{}/reels_{}", processed_dir, file_base_name);

    // --- [4] Step 2: FFmpeg (Encoding) ---
    print!("Processing Step 2 (Encoding)... ");
    io::stdout().flush()?;

    let filter_complex = format!(
        "[0:v]scale=1080:-1,pad=1080:1920:(ow-iw)/2:(oh-ih)/2:black,setpts=0.98*PTS[v]; \
         [1:v]format=rgba,colorchannelmixer=aa=0.5[logo]; \
         [v]drawtext=text='{}':fontfile={}:fontsize=65:fontcolor=white:x=(w-text_w)/2:y=200, \
            drawtext=text='{}':fontfile={}:fontsize=55:fontcolor=yellow:x=(w-text_w)/2:y=h-350[txt]; \
         [txt][logo]overlay=(W-w)/2:H-h-100[outv]",
        top_text, font_path, bottom_text, font_path
    );

    let ffmpeg_status = Command::new("ffmpeg")
        .args(&[
            "-i",
            &raw_file,
            "-i",
            &logo_img,
            "-filter_complex",
            &filter_complex,
            "-map",
            "[outv]",
            "-map",
            "0:a",
            "-c:v",
            "libx264",
            "-crf",
            "23",
            "-preset",
            "veryfast",
            &out_file,
            "-y",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;

    if ffmpeg_status.success() {
        println!("Done.");
        println!("==========================================");
        println!("Final Output: {}", out_file);
        println!("==========================================");
    } else {
        println!("Failed.");
        std::process::exit(1);
    }

    Ok(())
}

fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).unwrap();
    buffer.trim().to_string()
}
