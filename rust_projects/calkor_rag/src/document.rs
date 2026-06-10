use std::fs;
use std::path::Path;

// 파싱 에러 정의
#[derive(Debug)]
pub enum ParseError {
    IoError(std::io::Error),
    UnsupportedFormat,
    ExtractionFailed(String),
}

// 파서 공통 인터페이스 (Trait)
pub trait DocumentParser {
    fn extract_text(&self, path: &str) -> Result<String, ParseError>;
}

// 텍스트/마크다운 파서 구현
pub struct TextParser;
impl DocumentParser for TextParser {
    fn extract_text(&self, path: &str) -> Result<String, ParseError> {
        fs::read_to_string(path).map_err(ParseError::IoError)
    }
}

// PDF 파서 구현 (스켈레톤)
pub struct PdfParser;
impl DocumentParser for PdfParser {
    fn extract_text(&self, path: &str) -> Result<String, ParseError> {
        // TODO: pdf-extract 크레이트 연동 로직
        Ok(format!("[PDF 텍스트 추출 완료: {}]", path))
    }
}

// 엑셀 파서 구현 (스켈레톤) - 마크다운 테이블 변환 특화
pub struct ExcelParser;
impl DocumentParser for ExcelParser {
    fn extract_text(&self, path: &str) -> Result<String, ParseError> {
        // TODO: calamine 크레이트 연동 및 마크다운 표 변환 로직
        Ok(format!("[Excel 마크다운 변환 완료: {}]", path))
    }
}

// 팩토리 라우터 함수
pub fn get_parser(file_path: &str) -> Result<Box<dyn DocumentParser>, ParseError> {
    let extension = Path::new(file_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "txt" | "md" => Ok(Box::new(TextParser)),
        "pdf" => Ok(Box::new(PdfParser)),
        "xlsx" | "xls" => Ok(Box::new(ExcelParser)),
        // "csv" => Ok(Box::new(CsvParser)),
        // "pptx" => Ok(Box::new(PptxParser)),
        _ => Err(ParseError::UnsupportedFormat),
    }
}
