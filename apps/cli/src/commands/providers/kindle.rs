use crate::commands::AppContext;
use crate::commands::providers::{ExtractionProvider, HighlightData};
use anyhow::Result;
use datasources::domain::DataSource;
use fantoccini::wd::TimeoutConfiguration;
use fantoccini::{ClientBuilder, Locator};
use highlights::domain::highlight::Highlight;
use std::time::Duration;

#[derive(Debug)]
pub struct KindleExtractor {}

impl KindleExtractor {
    pub fn new() -> Self {
        Self {}
    }
}

// This extraction is not done headless because it needs auth.
#[async_trait::async_trait]
impl ExtractionProvider for KindleExtractor {
    fn name(&self) -> &str {
        "kindle"
    }

    fn description(&self) -> &str {
        "extract highlights from read page"
    }

    async fn extract(&self, _ctx: &AppContext) -> Result<Vec<Highlight>> {
        let client = ClientBuilder::native()
            .connect("http://localhost:4444")
            .await
            .expect("This provider expects a driver connection on host:4444. You can use geckodriver for this");

        let timeouts_config = TimeoutConfiguration::new(Some(Duration::from_secs(600)), None, None);

        let _ = client
            .update_timeouts(timeouts_config)
            .await
            .expect("Time out configuration error");

        client.goto("https://read.amazon.com/kp/notebook").await?;

        // Wait 10 seconds
        tokio::time::sleep(Duration::from_secs(10)).await;

        // Wait for book elements to be present
        client
            .wait()
            .for_element(Locator::Css("div.a-row.kp-notebook-library-each-book a"))
            .await?;

        // Execute extraction script (starts async scraping)
        let js_script = include_str!("../../../scripts/kindleExtraction.js");
        let _ = client.execute(js_script, vec![]).await?;

        // Wait for the scraping to complete by polling for the completion flag
        // The script sets window.SCRAPING_COMPLETE when done
        let mut attempts = 0;
        let max_attempts = 300; // 5 minutes max (300 * 1 second)

        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            attempts += 1;

            let is_complete = client
                .execute("return window.SCRAPING_COMPLETE === true;", vec![])
                .await?;

            if is_complete.as_bool().unwrap_or(false) {
                break;
            }

            if attempts >= max_attempts {
                anyhow::bail!("Scraping timed out after {} seconds", max_attempts);
            }
        }

        // Get the results from window.SCRAPING_RESULT
        let result = client
            .execute("return window.SCRAPING_RESULT;", vec![])
            .await?;

        // Parse JSON result - result is already a JsonValue
        let highlights_data: Vec<HighlightData> = serde_json::from_value(result)?;

        // Convert to Highlight objects
        let highlights: Vec<Highlight> = highlights_data
            .into_iter()
            .map(|data| {
                let datasource = DataSource::new_book(
                    data.datasource.title,
                    data.datasource.author,
                    data.datasource.cover,
                );
                Highlight::new(data.content, datasource, None)
            })
            .collect();

        Ok(highlights)
    }
}
