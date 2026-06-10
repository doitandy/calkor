mod document;

use document::get_parser;

#[tokio::main]
async fn main() {
    println!("🚀 CalKor Local RAG CLI 초기화 중...");

    // 테스트용 타겟 파일 경로
    let target_file = "sample_policy.pdf";

    // Phase 1: 문서 파싱 라우팅 및 텍스트 추출
    println!("📄 타겟 파일 분석: {}", target_file);
    match get_parser(target_file) {
        Ok(parser) => {
            match parser.extract_text(target_file) {
                Ok(text) => {
                    println!("✅ 텍스트 추출 성공 (길이: {} bytes)", text.len());
                    // 추출된 텍스트 확인 (앞 100자)
                    // println!("미리보기: {}", &text[..100]);

                    // TODO: Phase 2 - 청킹(Chunking) 로직 연결
                    // chunk_text(text);

                    // TODO: Phase 3 - 로컬 임베딩 및 벡터 DB 저장
                    // embed_and_store(chunks).await;
                }
                Err(e) => eprintln!("❌ 텍스트 추출 실패: {:?}", e),
            }
        }
        Err(e) => eprintln!("❌ 지원하지 않는 포맷: {:?}", e),
    }
}
