use std::collections::HashMap;
use std::io::{BufReader, Read, Seek};
use std::path::Path;

use anyhow::{Context, Result};
use roxmltree::Document;
use scraper::{Html, Selector};
use shared::markdown::{HtmlToMarkdown, ToMarkdown};

use abf::container::{AbfContent, sha256_hex};
use abf::manifest::{AbfManifest, BookInfo, EpubFormatData, SourceInfo, SpineEntry, TocEntry};

// ============================================================================
// Internal OPF structures
// ============================================================================

struct OpfData {
    title: String,
    authors: Vec<String>,
    language: String,
    description: Option<String>,
    uid: Option<String>,
    epub_version: String,
    spine: Vec<String>,
}

#[derive(Clone)]
struct NavEntry {
    title: String,
    depth: usize,
}

struct NavTitle {
    by_href: HashMap<String, NavEntry>,
}

// ============================================================================
// OPF parser
// ============================================================================

fn parse_opf(opf_xml: &str) -> Result<OpfData> {
    let doc = Document::parse(opf_xml).context("failed to parse OPF XML")?;
    let root = doc.root_element();

    let epub_version = root.attribute("version").unwrap_or("2.0").to_string();

    let ns_dc = "http://purl.org/dc/elements/1.1/";

    let mut title = String::new();
    let mut authors = Vec::new();
    let mut language = String::new();
    let mut description = None;
    let mut uid = None;
    let unique_id_attr = root.attribute("unique-identifier");

    for node in root.descendants() {
        if node.tag_name().namespace() == Some(ns_dc) {
            match node.tag_name().name() {
                "title" => {
                    if title.is_empty() {
                        title = node.text().unwrap_or("").to_string();
                    }
                }
                "creator" => {
                    if let Some(t) = node.text() {
                        if !t.trim().is_empty() {
                            authors.push(t.trim().to_string());
                        }
                    }
                }
                "language" => {
                    if language.is_empty() {
                        language = node.text().unwrap_or("").to_string();
                    }
                }
                "description" => {
                    if description.is_none() {
                        description = node.text().map(|s| s.to_string());
                    }
                }
                "identifier" => {
                    let id_attr = node.attribute("id");
                    if uid.is_none() || id_attr == unique_id_attr {
                        uid = node.text().map(|s| s.to_string());
                    }
                }
                _ => {}
            }
        }
    }

    let mut manifest_map: HashMap<String, String> = HashMap::new();
    for node in root.descendants() {
        if node.tag_name().name() == "item"
            && node.parent().map(|p| p.tag_name().name()) == Some("manifest")
        {
            if let (Some(id), Some(href)) = (node.attribute("id"), node.attribute("href")) {
                manifest_map.insert(id.to_string(), href.to_string());
            }
        }
    }

    let mut spine = Vec::new();
    for node in root.descendants() {
        if node.tag_name().name() == "itemref"
            && node.parent().map(|p| p.tag_name().name()) == Some("spine")
        {
            if let Some(idref) = node.attribute("idref") {
                if let Some(href) = manifest_map.get(idref) {
                    spine.push(href.clone());
                }
            }
        }
    }

    Ok(OpfData {
        title: if title.is_empty() { "Unknown".to_string() } else { title },
        authors,
        language: if language.is_empty() { "en".to_string() } else { language },
        description,
        uid,
        epub_version,
        spine,
    })
}

// ============================================================================
// NCX / nav title extraction
// ============================================================================

fn parse_ncx_titles(ncx_xml: &str) -> NavTitle {
    let mut by_href: HashMap<String, NavEntry> = HashMap::new();
    if let Ok(doc) = Document::parse(ncx_xml) {
        fn walk_nav_points(
            node: roxmltree::Node,
            depth: usize,
            by_href: &mut HashMap<String, NavEntry>,
        ) {
            for child in node.children() {
                if child.tag_name().name() == "navPoint" {
                    let mut label = None;
                    let mut src = None;
                    for grandchild in child.children() {
                        match grandchild.tag_name().name() {
                            "navLabel" => {
                                label = grandchild
                                    .descendants()
                                    .find(|n| n.tag_name().name() == "text")
                                    .and_then(|n| n.text())
                                    .map(|s| s.trim().to_string());
                            }
                            "content" => {
                                src = grandchild.attribute("src").map(|s| {
                                    s.split('#').next().unwrap_or(s).to_string()
                                });
                            }
                            _ => {}
                        }
                    }
                    if let (Some(l), Some(s)) = (label, src) {
                        by_href.entry(s).or_insert(NavEntry {
                            title: l,
                            depth,
                        });
                    }
                    // Recurse into nested navPoints
                    walk_nav_points(child, depth + 1, by_href);
                }
            }
        }

        // Find the navMap and walk from there
        let nav_map = doc
            .root_element()
            .descendants()
            .find(|n| n.tag_name().name() == "navMap")
            .unwrap_or(doc.root_element());
        walk_nav_points(nav_map, 0, &mut by_href);
    }
    NavTitle { by_href }
}

fn parse_nav_titles(nav_html: &str) -> NavTitle {
    let mut by_href: HashMap<String, NavEntry> = HashMap::new();
    let html = Html::parse_document(nav_html);

    // Find the toc nav element
    let nav_sel =
        Selector::parse("nav[epub\\:type='toc']").unwrap_or(Selector::parse("nav").unwrap());
    if let Some(nav) = html.select(&nav_sel).next() {
        // Walk the nested ol/li structure to extract depth
        let ol_sel = Selector::parse("ol").unwrap();
        if let Some(ol) = nav.select(&ol_sel).next() {
            walk_nav_ol(ol, 0, &mut by_href);
        }
    }

    // Fallback: if no structured entries found, do a flat scan
    if by_href.is_empty() {
        if let Ok(sel) = Selector::parse("nav[epub\\:type='toc'] a, nav a") {
            for a in html.select(&sel) {
                let href = a.value().attr("href").unwrap_or("").to_string();
                let href = href.split('#').next().unwrap_or("").to_string();
                let title = a.text().collect::<String>().trim().to_string();
                if !href.is_empty() && !title.is_empty() {
                    by_href.entry(href).or_insert(NavEntry { title, depth: 0 });
                }
            }
        }
    }

    NavTitle { by_href }
}

fn walk_nav_ol(
    ol: scraper::ElementRef,
    depth: usize,
    by_href: &mut HashMap<String, NavEntry>,
) {
    let a_sel = Selector::parse("a").unwrap();
    let nested_ol_sel = Selector::parse("ol").unwrap();

    for child in ol.children() {
        if let Some(li) = scraper::ElementRef::wrap(child) {
            if li.value().name() != "li" {
                continue;
            }
            // Extract the link from this li
            if let Some(a) = li.select(&a_sel).next() {
                let href = a.value().attr("href").unwrap_or("").to_string();
                let href = href.split('#').next().unwrap_or("").to_string();
                let title = a.text().collect::<String>().trim().to_string();
                if !href.is_empty() && !title.is_empty() {
                    by_href.entry(href).or_insert(NavEntry { title, depth });
                }
            }
            // Recurse into nested ol
            if let Some(nested_ol) = li.select(&nested_ol_sel).next() {
                walk_nav_ol(nested_ol, depth + 1, by_href);
            }
        }
    }
}

// ============================================================================
// Helpers
// ============================================================================

fn collect_image_paths(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let img_sel = Selector::parse("img").unwrap();
    doc.select(&img_sel)
        .filter_map(|el| el.value().attr("src"))
        .filter(|src| {
            !src.starts_with("http://")
                && !src.starts_with("https://")
                && !src.starts_with("data:")
                && !src.is_empty()
        })
        .map(|s| s.to_string())
        .collect()
}

fn inline_footnotes(html: &str) -> String {
    let doc = Html::parse_document(html);
    let mut footnotes: HashMap<String, String> = HashMap::new();
    let fn_sel = Selector::parse(
        "[epub\\:type='footnote'], [epub\\:type='endnote'], [role='doc-footnote'], aside, [epub\\:type='rearnote']",
    )
    .unwrap_or_else(|_| Selector::parse("aside").unwrap());

    for el in doc.select(&fn_sel) {
        if let Some(id) = el.value().attr("id") {
            let text = el.text().collect::<String>().trim().to_string();
            if !text.is_empty() {
                footnotes.insert(id.to_string(), text);
            }
        }
    }

    if footnotes.is_empty() {
        return html.to_string();
    }

    let mut result = html.to_string();
    let mut n = 1usize;
    let mut replacements: Vec<(String, String, String)> = Vec::new();

    for (id, text) in &footnotes {
        let fragment = format!("#{}", id);
        if result.contains(&fragment) {
            let marker = format!("[^{}]", n);
            let definition = format!("[^{}]: {}", n, text);
            replacements.push((id.clone(), marker, definition));
            n += 1;
        }
    }

    if !replacements.is_empty() {
        let mut defs = String::from("\n\n");
        for (_, _, def) in &replacements {
            defs.push_str(def);
            defs.push('\n');
        }
        if let Some(pos) = result.rfind("</body>") {
            result.insert_str(pos, &defs);
        } else {
            result.push_str(&defs);
        }
    }

    result
}

fn find_nav_titles<R: Read + Seek>(archive: &mut zip::ZipArchive<R>, opf_dir: &str) -> NavTitle {
    let nav_candidates = ["nav.xhtml", "nav.html", "OEBPS/nav.xhtml", "OEBPS/nav.html"];
    for candidate in &nav_candidates {
        if let Ok(mut entry) = archive.by_name(candidate) {
            let mut content = String::new();
            if entry.read_to_string(&mut content).is_ok() {
                return parse_nav_titles(&content);
            }
        }
    }
    let ncx_candidates = if opf_dir.is_empty() {
        vec!["toc.ncx".to_string()]
    } else {
        vec![format!("{}/toc.ncx", opf_dir), "toc.ncx".to_string()]
    };
    for candidate in &ncx_candidates {
        if let Ok(mut entry) = archive.by_name(candidate) {
            let mut content = String::new();
            if entry.read_to_string(&mut content).is_ok() {
                return parse_ncx_titles(&content);
            }
        }
    }
    NavTitle { by_href: HashMap::new() }
}

fn extract_opf_path(container_xml: &str) -> Result<String> {
    let doc = Document::parse(container_xml).context("failed to parse container.xml")?;
    for node in doc.root_element().descendants() {
        if node.tag_name().name() == "rootfile" {
            if let Some(path) = node.attribute("full-path") {
                return Ok(path.to_string());
            }
        }
    }
    anyhow::bail!("no rootfile found in container.xml")
}

// ============================================================================
// Public API — returns AbfContent
// ============================================================================

pub fn convert_epub_to_abf_content(epub_path: &Path) -> Result<AbfContent> {
    let source_bytes = std::fs::read(epub_path)
        .with_context(|| format!("failed to read EPUB: {}", epub_path.display()))?;
    let source_hash = sha256_hex(&source_bytes);
    let source_filename = epub_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("original.epub")
        .to_string();

    let file = std::fs::File::open(epub_path)
        .with_context(|| format!("failed to open EPUB: {}", epub_path.display()))?;
    let mut archive =
        zip::ZipArchive::new(BufReader::new(file)).context("failed to open EPUB ZIP")?;

    let opf_path = {
        let mut container_content = String::new();
        archive
            .by_name("META-INF/container.xml")
            .context("missing META-INF/container.xml")?
            .read_to_string(&mut container_content)?;
        extract_opf_path(&container_content)?
    };

    let opf_dir = Path::new(&opf_path)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    let opf_data = {
        let mut opf_content = String::new();
        archive
            .by_name(&opf_path)
            .with_context(|| format!("missing OPF: {opf_path}"))?
            .read_to_string(&mut opf_content)?;
        parse_opf(&opf_content)?
    };

    let nav_titles = find_nav_titles(&mut archive, &opf_dir);

    let mut chapters: Vec<(String, Vec<u8>)> = Vec::new();
    let mut all_image_paths: Vec<String> = Vec::new();
    let mut spine_entries: Vec<SpineEntry> = Vec::new();
    let mut toc_entries: Vec<TocEntry> = Vec::new();

    for (order, spine_href) in opf_data.spine.iter().enumerate() {
        let full_href = if opf_dir.is_empty() {
            spine_href.clone()
        } else {
            format!("{}/{}", opf_dir, spine_href)
        };
        let full_href = full_href.replace('\\', "/");

        let mut html_content = String::new();
        let found = archive.by_name(&full_href).ok().map(|mut e| {
            let mut s = String::new();
            let _ = e.read_to_string(&mut s);
            s
        });
        if let Some(content) = found {
            html_content = content;
        } else if let Ok(mut entry) = archive.by_name(spine_href) {
            entry.read_to_string(&mut html_content)?;
        }

        let html_content = inline_footnotes(&html_content);
        let img_paths = collect_image_paths(&html_content);
        let converter = HtmlToMarkdown::new();
        let mut md = converter.convert(&html_content).unwrap_or_default();

        let spine_dir = Path::new(spine_href)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let resolved_images: Vec<String> = img_paths
            .into_iter()
            .map(|img| {
                if img.starts_with("http://")
                    || img.starts_with("https://")
                    || img.starts_with("data:")
                {
                    return img;
                }
                let rel = if spine_dir.is_empty() {
                    img.clone()
                } else {
                    format!("{}/{}", spine_dir, img)
                };
                if opf_dir.is_empty() || rel.starts_with(&format!("{}/", opf_dir)) {
                    rel
                } else {
                    format!("{}/{}", opf_dir, rel)
                }
            })
            .collect();
        all_image_paths.extend(resolved_images);

        if !md.ends_with('\n') {
            md.push('\n');
        }

        let filename = format!("content/ch-{:03}.md", order);
        let nav_entry = nav_titles.by_href.get(spine_href.as_str());

        // Only prepend a heading for items that are in the NCX/nav TOC
        if let Some(entry) = &nav_entry {
            let depth = entry.depth;
            let heading_level = depth + 1;
            let heading_prefix = "#".repeat(heading_level);
            let heading = format!("{} {}\n\n", heading_prefix, entry.title);

            let already_has_heading =
                md.starts_with(&format!("{} {}", heading_prefix, entry.title));
            if !already_has_heading {
                md = format!("{}{}", heading, md);
            }
        }

        // Every spine item gets a spine entry (for sequential reading)
        spine_entries.push(SpineEntry {
            id: format!("ch-{:03}", order),
            file: filename.clone(),
            spine_order: order,
        });

        // Only add to TOC if the spine item has a corresponding NCX/nav entry.
        // Spine-only items (metadata pages, decorative title pages, etc.) are still
        // emitted as chapter files but don't appear in the navigable TOC.
        if let Some(entry) = &nav_entry {
            toc_entries.push(TocEntry {
                id: format!("ch-{:03}", order),
                title: entry.title.clone(),
                file: filename.clone(),
                spine_order: order,
                depth: entry.depth,
            });
        }

        chapters.push((filename, md.into_bytes()));
    }

    // Collect image assets from EPUB zip (deduplicated)
    let mut assets: Vec<(String, Vec<u8>)> = Vec::new();
    let mut seen_assets: std::collections::HashSet<String> = std::collections::HashSet::new();
    if !all_image_paths.is_empty() {
        let epub_file = std::fs::File::open(epub_path)?;
        let mut epub_zip = zip::ZipArchive::new(epub_file)?;
        for img_path in &all_image_paths {
            let normalized = img_path.replace('\\', "/");
            if normalized.starts_with("http") || normalized.starts_with("data:") {
                continue;
            }
            if let Ok(mut entry) = epub_zip.by_name(&normalized) {
                let asset_name = Path::new(&normalized)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&normalized);
                let dest = format!("source/assets/{}", asset_name);
                if seen_assets.insert(dest.clone()) {
                    let mut buf = Vec::new();
                    entry.read_to_end(&mut buf)?;
                    assets.push((dest, buf));
                }
            }
        }
    }

    let book_info = BookInfo {
        title: opf_data.title,
        authors: opf_data.authors,
        language: opf_data.language,
        description: opf_data.description,
    };

    let epub_format_data = EpubFormatData {
        uid: opf_data.uid,
        epub_version: opf_data.epub_version,
        spine: spine_entries,
        toc: toc_entries,
    };

    let source_info = SourceInfo {
        format: "epub".to_string(),
        filename: source_filename,
        hash: source_hash,
        size_bytes: source_bytes.len() as u64,
    };

    let manifest = AbfManifest::new_epub(source_info.clone(), book_info, epub_format_data);

    Ok(AbfContent {
        manifest,
        chapters,
        source_bytes: Some(source_bytes),
        assets,
    })
}
