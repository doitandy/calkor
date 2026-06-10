use csv::ReaderBuilder;
use image::Luma;
use qrcode::QrCode;
use std::fs;
use std::io::{self, Write};

fn main() {
    let base_path = "/home/hjs/calkor_qr_output";

    // 저장 폴더 사전 생성
    if let Err(e) = fs::create_dir_all(base_path) {
        eprintln!("❌ 폴더 생성 실패: {}. 권한 확인 필요.", e);
        return;
    }

    loop {
        println!("\n--- CalKor QR 관리 시스템 (v1.3) ---");
        println!("1. CSV 파일 일괄 처리 (emp_contact.csv)");
        println!("2. 개별 QR 코드 수동 생성");
        println!("q. 프로그램 종료");

        let choice = get_input("\n메뉴 선택: ");

        match choice.to_lowercase().as_str() {
            "1" => process_csv(base_path),
            "2" => process_individual(base_path),
            "q" => break,
            _ => println!("❌ 잘못된 선택임."),
        }
    }
}

// --- [기능 1] CSV 일괄 처리 ---
fn process_csv(base_path: &str) {
    let file_path = "emp_contact.csv";

    let mut rdr = match ReaderBuilder::new().has_headers(true).from_path(file_path) {
        Ok(r) => r,
        Err(_) => {
            eprintln!(
                "❌ '{}' 파일을 찾을 수 없음. 프로젝트 루트 폴더를 확인 바람.",
                file_path
            );
            return;
        }
    };

    println!("\n🚀 QR 생성 시작...");

    for result in rdr.records() {
        let record = match result {
            Ok(rec) => rec,
            Err(_) => continue,
        };

        // CSV 필드 분석 기반 인덱스 (1:First, 2:Last, 4:Phone, 5:Ext, 6:Email)
        let first_name = record.get(1).unwrap_or("");
        let last_name = record.get(2).unwrap_or("");
        let direct = record.get(4).unwrap_or("");
        let ext = record.get(5).unwrap_or("");
        let email = record.get(6).unwrap_or("");

        if first_name.is_empty() && last_name.is_empty() {
            continue;
        }

        generate_qr(base_path, first_name, last_name, direct, ext, email);
    }
    println!("\n✅ 모든 QR 코드 생성 완료.");
}

// --- [기능 2] 개별 생성 ---
fn process_individual(base_path: &str) {
    let f_name = get_input("First Name: ");
    let l_name = get_input("Last Name: ");
    let direct = get_input("Direct Phone: ");
    let ext = get_input("Extension (없으면 엔터): ");
    let email = get_input("Email: ");

    generate_qr(base_path, &f_name, &l_name, &direct, &ext, &email);
}

// --- [공통 엔진] QR 생성 및 저장 (고객 저장 최적화) ---
fn generate_qr(base_path: &str, f_name: &str, l_name: &str, direct: &str, ext: &str, email: &str) {
    let full_name = format!("{} {}", f_name, l_name).trim().to_string();

    // 1. 전화번호 정제: 하이픈/공백 제거 숫자만 추출
    let clean_phone = direct
        .chars()
        .filter(|c| c.is_digit(10))
        .collect::<String>();

    // 2. 스마트 다이얼링 지원: 내선 번호가 있을 때만 콤마(,) 추가
    let phone_with_ext = if ext.is_empty() {
        format!("+1-{}", clean_phone)
    } else {
        format!("+1-{},{}", clean_phone, ext)
    };

    // 3. vCard 3.0 구성: ORG 필드에 회사명만 기입 (부서는 고객 선택권 부여)
    let vcard = format!(
        "BEGIN:VCARD\n\
         VERSION:3.0\n\
         FN:{full_name}\n\
         N:;{full_name};;;\n\
         ORG:CalKor Insurance Services\n\
         TEL;TYPE=WORK,VOICE:{}\n\
         TEL;TYPE=MAIN,VOICE:+1-213-387-5000\n\
         EMAIL;TYPE=INTERNET:{}\n\
         ADR;TYPE=WORK:;;3255 Wilshire Blvd, Ste 1500;Los Angeles;CA;90010;USA\n\
         URL:http://www.calkor.com\n\
         END:VCARD",
        phone_with_ext, email
    );

    let safe_name = full_name.to_lowercase().replace(" ", "_");
    let full_path = format!("{}/QR_{}_{}.png", base_path, safe_name, clean_phone);

    // QR 생성 및 렌더링
    let code = QrCode::new(vcard.as_bytes()).expect("인코딩 실패");
    let image = code
        .render::<Luma<u8>>()
        .module_dimensions(8, 8)
        .quiet_zone(true)
        //        .dark_color(Rgb([0, 75, 35])) // 👈 CalKor Deep Green (#004B23)
        // .light_color(Rgb([255, 255, 255]))
        .build();

    if let Err(e) = image.save(&full_path) {
        eprintln!("❌ 저장 실패 ({}): {}", full_name, e);
    } else {
        println!("✅ 생성 완료: {}", full_path);
    }
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
