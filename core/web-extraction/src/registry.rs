use crate::ExtractedPage;
use crate::WebExtractor;

pub struct ExtractorRegistry {
    extractors: Vec<Box<dyn WebExtractor>>,
}

impl ExtractorRegistry {
    pub fn new() -> Self {
        Self {
            extractors: Vec::new(),
        }
    }

    pub fn register(&mut self, extractor: Box<dyn WebExtractor>) {
        self.extractors.push(extractor);
    }

    pub fn find_extractor(&self, url: &url::Url, html: &str) -> Option<&dyn WebExtractor> {
        for extractor in &self.extractors {
            if extractor.matches_url(url) && extractor.can_extract(url, html) {
                return Some(extractor.as_ref());
            }
        }
        None
    }

    pub fn extract(&self, url: &url::Url, html: &str) -> anyhow::Result<ExtractedPage> {
        match self.find_extractor(url, html) {
            Some(extractor) => extractor.extract(url, html),
            None => anyhow::bail!("no extractor found for URL: {}", url),
        }
    }
}

impl Default for ExtractorRegistry {
    fn default() -> Self {
        let mut registry = Self::new();

        registry.register(Box::new(crate::site_specific::SubstackExtractor::new()));
        registry.register(Box::new(crate::site_specific::TwitterExtractor::new()));
        registry.register(Box::new(crate::generic::GenericExtractor::new()));

        registry
    }
}

impl std::fmt::Debug for ExtractorRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExtractorRegistry")
            .field("extractors", &self.extractors.len())
            .finish()
    }
}
