use anyhow::Result;
use serde::Deserialize;

#[derive(Deserialize)]
struct ChartResponse {
    chart: Chart,
}

#[derive(Deserialize)]
struct Chart {
    result: Option<Vec<ChartResult>>,
}

#[derive(Deserialize)]
struct ChartResult {
    meta: Meta,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Meta {
    symbol: String,
    regular_market_price: f64,
    previous_close: f64,
    regular_market_volume: Option<u64>,
    regular_market_day_high: Option<f64>,
    regular_market_day_low: Option<f64>,
}

pub async fn quote(symbol: &str) -> Result<String> {
    let url = format!(
        "https://query2.finance.yahoo.com/v8/finance/chart/{}",
        symbol.to_uppercase()
    );

    let client = reqwest::Client::new();
    let resp: ChartResponse = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await?
        .json()
        .await?;

    match resp.chart.result {
        Some(results) if !results.is_empty() => {
            let m = &results[0].meta;
            let change = m.regular_market_price - m.previous_close;
            let pct = (change / m.previous_close) * 100.0;
            let arrow = if change >= 0.0 { "▲" } else { "▼" };

            let vol = m
                .regular_market_volume
                .map(fmt_volume)
                .unwrap_or_else(|| "-".to_string());

            let hi_lo = match (m.regular_market_day_high, m.regular_market_day_low) {
                (Some(h), Some(l)) => format!("\n고가: ${h:.2}  저가: ${l:.2}"),
                _ => String::new(),
            };

            Ok(format!(
                "{sym}  ${price:.2}  {arrow} {change:+.2} ({pct:+.2}%)\n거래량: {vol}{hi_lo}",
                sym = m.symbol,
                price = m.regular_market_price,
            ))
        }
        _ => Err(anyhow::anyhow!("종목을 찾을 수 없음: {}", symbol)),
    }
}

fn fmt_volume(v: u64) -> String {
    if v >= 1_000_000 {
        format!("{:.1}M", v as f64 / 1_000_000.0)
    } else if v >= 1_000 {
        format!("{:.1}K", v as f64 / 1_000.0)
    } else {
        v.to_string()
    }
}
