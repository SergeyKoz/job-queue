use crate::application::jobs_stat::JobsSummary;
use crate::infrastructure::app_config::OutputFormat;

pub fn render_jobs_summary(
    summary: &JobsSummary,
    output_format: &OutputFormat,
) -> Result<String, serde_json::Error> {
    Ok(match output_format {
        OutputFormat::Text => render_text_summary(summary),
        OutputFormat::Json => serde_json::to_string_pretty(summary)?,
    })
}

fn render_text_summary(summary: &JobsSummary) -> String {
    format!(
        "{} задача Succeeded, {} DeadLettered, {} спроб загалом",
        summary.succeeded, summary.dead_lettered, summary.attempts
    )
}
