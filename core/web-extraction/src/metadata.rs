use scraper::{Html, Selector};

pub struct MetadataExtractor;

#[derive(Debug, Default)]
pub struct PageMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub published: Option<String>,
    pub domain: String,
    pub favicon: Option<String>,
    pub image: Option<String>,
    pub language: Option<String>,
    pub site_name: Option<String>,
}

impl MetadataExtractor {
    pub fn extract(html: &str, page_url: &url::Url) -> anyhow::Result<PageMetadata> {
        let doc = Html::parse_document(html);
        let domain = page_url.host_str().unwrap_or("unknown").to_string();

        let schema_data = Self::extract_schema_org(&doc);
        let og_data = Self::extract_og(&doc);
        let twitter_data = Self::extract_twitter(&doc);
        let meta_data = Self::extract_meta(&doc);
        let dom_data = Self::extract_dom(&doc);

        let title = og_data
            .title
            .or_else(|| twitter_data.title.clone())
            .or_else(|| schema_data.title.clone())
            .or_else(|| meta_data.title.clone())
            .or_else(|| dom_data.title.clone())
            .map(|t| Self::clean_title(&t, &domain));

        let author = og_data
            .author
            .or_else(|| twitter_data.author.clone())
            .or_else(|| schema_data.author.clone())
            .or_else(|| meta_data.author.clone());

        let description = og_data
            .description
            .or_else(|| twitter_data.description.clone())
            .or_else(|| schema_data.description.clone())
            .or_else(|| meta_data.description.clone());

        let published = og_data
            .published_time
            .or(schema_data.published_time.clone())
            .or(meta_data.published_time);

        let image = og_data
            .image
            .or_else(|| twitter_data.image.clone())
            .or(schema_data.image);

        let favicon = Self::extract_favicon(&doc, page_url);
        let language = og_data
            .language
            .or(schema_data.language.clone())
            .or(meta_data.language);

        let site_name = og_data.site_name.or(schema_data.site_name.clone());

        Ok(PageMetadata {
            title,
            author,
            description,
            published,
            domain,
            favicon,
            image,
            language,
            site_name,
        })
    }

    fn clean_title(title: &str, domain: &str) -> String {
        let separators = ['|', '/', '·', '-', '—'];
        let title = title.trim().to_string();

        for sep in separators {
            let parts: Vec<&str> = title.split(sep).collect();
            if parts.len() == 2 {
                let left = parts[0].trim();
                let right = parts[1].trim();
                if (left.len() <= 3 && right.len() > left.len() * 2)
                    || (right.len() <= 3 && left.len() > right.len() * 2)
                {
                    return if left.len() <= 3 {
                        right.to_string()
                    } else {
                        left.to_string()
                    };
                }
            }
        }

        let domain_parts: Vec<&str> = domain.split('.').collect();
        if domain_parts.len() >= 2 {
            let site_name = domain_parts[domain_parts.len() - 2];
            let title_lower = title.to_lowercase();
            let site_lower = site_name.to_lowercase();
            if title_lower.ends_with(&format!(" - {}", site_lower))
                || title_lower.starts_with(&format!("{} - ", site_lower))
            {
                let clean: String = title
                    .chars()
                    .skip_while(|c| c.to_lowercase().ne(site_lower.chars()))
                    .skip(1)
                    .collect();
                return clean.trim().trim_start_matches('-').trim().to_string();
            }
        }

        title
    }

    fn extract_schema_org(doc: &Html) -> SchemaOrgData {
        let sel = Selector::parse("script[type='application/ld+json']").ok();
        let mut data = SchemaOrgData::default();

        if let Some(sel) = sel {
            if let Some(el) = doc.select(&sel).next() {
                let json_text: String = el.text().collect();
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&json_text) {
                    data = Self::parse_schema_json(&json);
                }
            }
        }

        data
    }

    fn parse_schema_json(value: &serde_json::Value) -> SchemaOrgData {
        let mut data = SchemaOrgData::default();

        if let Some(obj) = value.as_object() {
            if let Some(tp) = obj.get("type").and_then(|v| v.as_str()) {
                if tp == "Article" || tp == "NewsArticle" || tp == "BlogPosting" || tp == "WebPage"
                {
                    data.title = obj
                        .get("headline")
                        .and_then(|v| v.as_str())
                        .map(String::from);
                    data.description = obj
                        .get("description")
                        .and_then(|v| v.as_str())
                        .map(String::from);

                    if let Some(author) = obj.get("author") {
                        if let Some(name) = author.get("name").and_then(|v| v.as_str()) {
                            data.author = Some(String::from(name));
                        } else if let Some(author_arr) = author.as_array() {
                            if let Some(first) = author_arr.first() {
                                data.author =
                                    first.get("name").and_then(|v| v.as_str()).map(String::from);
                            }
                        }
                    }

                    data.published_time = obj
                        .get("datePublished")
                        .and_then(|v| v.as_str())
                        .map(String::from);
                    data.image = obj.get("image").and_then(|v| {
                        if let Some(s) = v.as_str() {
                            Some(String::from(s))
                        } else if let Some(obj) = v.as_object() {
                            obj.get("url").and_then(|u| u.as_str()).map(String::from)
                        } else {
                            None
                        }
                    });
                    data.language = obj
                        .get("inLanguage")
                        .and_then(|v| v.as_str())
                        .map(String::from);
                    data.site_name = obj
                        .get("publisher")
                        .and_then(|v| v.get("name"))
                        .and_then(|v| v.as_str())
                        .map(String::from);
                }
            }
        }

        data
    }

    fn extract_og(doc: &Html) -> OgData {
        let mut data = OgData::default();
        let og_prefix = "meta[property='og:";

        if let Ok(sel) = Selector::parse(&format!("{}title']", og_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.title = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}description']", og_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.description = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}author']", og_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.author = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}published_time']", og_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.published_time = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}image']", og_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.image = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}site_name']", og_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.site_name = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}locale']", og_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.language = el.value().attr("content").map(String::from);
            }
        }

        data
    }

    fn extract_twitter(doc: &Html) -> TwitterData {
        let mut data = TwitterData::default();
        let twitter_prefix = "meta[name='twitter:";

        if let Ok(sel) = Selector::parse(&format!("{}title']", twitter_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.title = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}description']", twitter_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.description = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}image']", twitter_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.image = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse(&format!("{}creator']", twitter_prefix)) {
            if let Some(el) = doc.select(&sel).next() {
                data.author = el.value().attr("content").map(String::from);
            }
        }

        data
    }

    fn extract_meta(doc: &Html) -> MetaData {
        let mut data = MetaData::default();

        if let Ok(sel) = Selector::parse("meta[name='author']") {
            if let Some(el) = doc.select(&sel).next() {
                data.author = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse("meta[name='description']") {
            if let Some(el) = doc.select(&sel).next() {
                data.description = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse("meta[name='publishDate']") {
            if let Some(el) = doc.select(&sel).next() {
                data.published_time = el.value().attr("content").map(String::from);
            }
        }

        if let Ok(sel) = Selector::parse("meta[name='language']") {
            if let Some(el) = doc.select(&sel).next() {
                data.language = el.value().attr("content").map(String::from);
            }
        }

        data
    }

    fn extract_dom(doc: &Html) -> DomData {
        let mut data = DomData::default();

        if let Ok(sel) = Selector::parse("title") {
            if let Some(el) = doc.select(&sel).next() {
                data.title = Some(el.inner_html());
            }
        }

        if let Ok(sel) = Selector::parse("time[datetime]") {
            if let Some(el) = doc.select(&sel).next() {
                data.published_time = el.value().attr("datetime").map(String::from);
            }
        }

        data
    }

    fn extract_favicon(doc: &Html, page_url: &url::Url) -> Option<String> {
        let sel = Selector::parse("link[rel='icon']").ok()?;
        let el = doc.select(&sel).next()?;
        let href = el.value().attr("href")?;

        if href.starts_with("http") {
            Some(href.to_string())
        } else if href.starts_with("//") {
            Some(format!("https:{}", href))
        } else {
            page_url.join(href).ok().map(|u| u.to_string())
        }
    }
}

#[derive(Default)]
struct SchemaOrgData {
    title: Option<String>,
    author: Option<String>,
    description: Option<String>,
    published_time: Option<String>,
    image: Option<String>,
    language: Option<String>,
    site_name: Option<String>,
}

#[derive(Default)]
struct OgData {
    title: Option<String>,
    author: Option<String>,
    description: Option<String>,
    published_time: Option<String>,
    image: Option<String>,
    site_name: Option<String>,
    language: Option<String>,
}

#[derive(Default)]
struct TwitterData {
    title: Option<String>,
    author: Option<String>,
    description: Option<String>,
    image: Option<String>,
}

#[derive(Default)]
struct MetaData {
    author: Option<String>,
    description: Option<String>,
    published_time: Option<String>,
    language: Option<String>,
    title: Option<String>,
}

#[derive(Default)]
struct DomData {
    title: Option<String>,
    published_time: Option<String>,
}
