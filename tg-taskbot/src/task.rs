use anyhow::Result;
use serde::Deserialize;
use tokio::process::Command;

#[derive(Deserialize, Debug)]
pub struct Task {
    pub id: u64,
    pub description: String,
    pub project: Option<String>,
    pub tags: Option<Vec<String>>,
    pub urgency: Option<f64>,
}

pub async fn add(description: &str) -> Result<String> {
    let output = Command::new("task")
        .args(["add", description])
        .output()
        .await?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(anyhow::anyhow!(
            "{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

pub async fn list() -> Result<Vec<Task>> {
    let output = Command::new("task")
        .args(["status:pending", "export"])
        .output()
        .await?;

    let tasks: Vec<Task> = serde_json::from_slice(&output.stdout)?;
    let mut sorted = tasks;
    sorted.sort_by(|a, b| {
        b.urgency
            .unwrap_or(0.0)
            .partial_cmp(&a.urgency.unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(sorted)
}

pub async fn done(id: u64) -> Result<()> {
    let output = Command::new("task")
        .args(["rc.confirmation=no", &id.to_string(), "done"])
        .output()
        .await?;

    if output.status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!(
            "{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

pub async fn annotate(id: u64, note: &str) -> Result<()> {
    let output = Command::new("task")
        .args([&id.to_string(), "annotate", note])
        .output()
        .await?;

    if output.status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!(
            "{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

pub async fn delete(id: u64) -> Result<()> {
    let output = Command::new("task")
        .args(["rc.confirmation=no", &id.to_string(), "delete"])
        .output()
        .await?;

    if output.status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!(
            "{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}
