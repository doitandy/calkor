use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

fn main() {
    // 1. 설정: 환경 변수에서 HOME 경로 가져오기
    let home_dir = env::var("HOME").expect("❌ HOME 환경 변수를 찾을 수 없습니다.");
    let raw_dir = format!("{}/factory_raw", home_dir);
    let processed_dir = format!("{}/factory_processed", home_dir);
    let character_img = format!("{}/my_logo.png", home_dir);

    // 디렉토리가 없으면 생성 (mkdir -p와 동일)
    fs::create_dir_all(&raw_dir).expect("❌ 원료 폴더 생성 실패");
    fs::create_dir_all(&processed_dir).expect("❌ 세탁 폴더 생성 실패");

    println!("==========================================");
    println!("        🚀 영상 자동화 공장 v1.0 (Rust)");
    println!("==========================================");

    // 2. 주소 입력 받기
    print!("▶ 다운로드할 영상 주소를 입력하세요: ");
    io::stdout().flush().unwrap(); // print! 매크로 사용 시 버퍼를 비워줘야 즉시 출력됨

    let mut video_url = String::new();
    io::stdin()
        .read_line(&mut video_url)
        .expect("❌ 입력을 읽는 데 실패했습니다.");
    let video_url = video_url.trim();

    if video_url.is_empty() {
        println!("❌ 주소가 입력되지 않았습니다. 종료합니다.");
        return;
    }

    // 3. 다운로드 및 파일명 추출 (yt-dlp)
    println!("🚚 1단계: 수집 중...");

    // 파일명만 먼저 가져오기
    let yt_dlp_name_cmd = Command::new("yt-dlp")
        .args([
            "--get-filename",
            "-o",
            "%(upload_date)s_%(title)s.mp4",
            video_url,
        ])
        .output()
        .expect("❌ yt-dlp 파일명 추출 실행 실패");

    let file_name = String::from_utf8_lossy(&yt_dlp_name_cmd.stdout)
        .trim()
        .to_string();

    if file_name.is_empty() {
        eprintln!("❌ 파일명을 가져오지 못했습니다. URL을 확인해주세요.");
        return;
    }

    // 실제 다운로드 실행
    Command::new("yt-dlp")
        .args([
            "-P",
            &raw_dir,
            "-f",
            "bestvideo+bestaudio/best",
            "--merge-output-format",
            "mp4",
            "-o",
            "%(upload_date)s_%(title)s.mp4",
            video_url,
        ])
        .status()
        .expect("❌ yt-dlp 다운로드 실패");

    let raw_file = format!("{}/{}", raw_dir, file_name);
    let out_file = format!("{}/processed_{}", processed_dir, file_name);

    // 4. 세탁 및 캐릭터 삽입 (FFmpeg)
    println!("🧼 2단계: 영상 세탁 및 캐릭터 삽입 중...");

    // FFmpeg 명령어 기본 뼈대 구성
    let mut ffmpeg_cmd = Command::new("ffmpeg");
    ffmpeg_cmd.arg("-i").arg(&raw_file);

    // 캐릭터 이미지 존재 여부에 따른 분기 처리
    if Path::new(&character_img).exists() {
        // 이미지가 있을 때: 복합 필터 적용 (투명도 + 오버레이)
        ffmpeg_cmd.args([
            "-i", &character_img,
            "-filter_complex", "[0:v]setpts=0.98*PTS,eq=saturation=1.1:contrast=1.05[v]; [1:v]format=rgba,colorchannelmixer=aa=0.5[logo]; [v][logo]overlay=W-w-10:10[outv]",
            "-map", "[outv]",
            "-map", "0:a",
        ]);
    } else {
        // 이미지가 없을 때: 배속 및 색감만 적용
        ffmpeg_cmd.args(["-vf", "setpts=0.98*PTS,eq=saturation=1.1:contrast=1.05"]);
    }

    // 공통 출력 설정 및 실행
    ffmpeg_cmd.args([
        "-c:v", "libx264", "-crf", "23", "-preset", "veryfast", &out_file,
        "-y", // 덮어쓰기
    ]);

    let ffmpeg_status = ffmpeg_cmd.status().expect("❌ FFmpeg 실행 실패");

    if ffmpeg_status.success() {
        println!("==========================================");
        println!("✅ 완료!");
        println!("📍 원본: {}", raw_file);
        println!("📍 결과: {}", out_file);
        println!("==========================================");
    } else {
        eprintln!("❌ FFmpeg 처리 중 오류가 발생했습니다.");
    }
}
