use pyo3::prelude::*;

#[pyfunction]
fn calculate_risk(premium: f64, loss_ratio: f64) -> PyResult<String> {
    let risk_score = premium * loss_ratio;
    Ok(format!("분석 결과: 위험 점수는 {:.2}점임.", risk_score))
}

// 주의: 함수 이름은 andy_core 여야 함 (Cargo.toml과 일치)
#[pymodule]
fn andy_core(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(calculate_risk, m)?)?;
    Ok(())
}
