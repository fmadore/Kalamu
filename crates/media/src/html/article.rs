//! Main-article selection and site-chrome filtering for saved web pages (#590).

use super::parse::{Element, Node};

/// Selects the element most likely to hold the web page's main article.
pub(super) fn choose_article(nodes: &[Node]) -> Option<&Element> {
    // 1. Explicit MediaWiki/Wikipedia article body.
    if let Some(wiki) = find_by_class_or_id(nodes, "mw-parser-output")
        && prose_score(wiki) >= 120
    {
        return Some(wiki);
    }
    // 2. Semantic `<article>` elements: if one stands out with real text, prefer it.
    let mut articles = Vec::new();
    collect_by_tag(nodes, "article", &mut articles);
    if articles.len() == 1 && prose_score(articles[0]) >= 80 {
        return Some(articles[0]);
    }
    if articles.len() > 1
        && let Some(&best) = articles.iter().max_by_key(|a| prose_score(a))
        && prose_score(best) >= 200
    {
        let total: usize = articles.iter().map(|a| prose_score(a)).sum();
        if prose_score(best) * 2 >= total {
            return Some(best);
        }
    }
    // 3. Semantic `<main>` container.
    if let Some(main) = find_element(nodes, "main")
        && prose_score(main) >= 80
    {
        return Some(main);
    }
    // 4. Highest-scoring content container among `div` and `section`.
    let mut best: Option<(&Element, usize)> = None;
    score_containers(nodes, &mut best);
    best.filter(|&(_, score)| score >= 120).map(|(el, _)| el)
}

pub(super) fn find_element<'a>(nodes: &'a [Node], tag: &str) -> Option<&'a Element> {
    for node in nodes {
        if let Node::Element(el) = node {
            if el.tag == tag {
                return Some(el);
            }
            if let Some(found) = find_element(&el.children, tag) {
                return Some(found);
            }
        }
    }
    None
}

pub(super) fn is_always_skipped(el: &Element) -> bool {
    matches!(
        el.tag.as_str(),
        "head" | "script" | "style" | "noscript" | "template" | "iframe" | "canvas"
    ) || el.has_attr("hidden")
        || el
            .attr("aria-hidden")
            .is_some_and(|v| v.eq_ignore_ascii_case("true"))
}

pub(super) fn is_web_chrome(el: &Element) -> bool {
    if is_always_skipped(el) {
        return true;
    }
    if matches!(
        el.tag.as_str(),
        "nav"
            | "header"
            | "footer"
            | "aside"
            | "form"
            | "button"
            | "input"
            | "select"
            | "option"
            | "menu"
            | "dialog"
            | "audio"
            | "video"
    ) {
        return true;
    }
    if let Some(role) = el.attr("role")
        && matches!(
            role.to_ascii_lowercase().as_str(),
            "navigation"
                | "banner"
                | "contentinfo"
                | "complementary"
                | "search"
                | "menu"
                | "menubar"
                | "toolbar"
                | "dialog"
        )
    {
        return true;
    }
    if has_positive_hint(el) {
        return false;
    }
    has_chrome_hint(el)
}

pub(super) fn plain_text(nodes: &[Node]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(t),
            Node::Element(el) => {
                if is_always_skipped(el) {
                    continue;
                }
                if el.tag == "br" {
                    out.push(' ');
                } else {
                    out.push_str(&plain_text(&el.children));
                }
            }
        }
    }
    out
}

pub(super) fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn find_by_class_or_id<'a>(nodes: &'a [Node], token: &str) -> Option<&'a Element> {
    for node in nodes {
        if let Node::Element(el) = node {
            if el.attr("id").is_some_and(|id| id == token)
                || el
                    .attr("class")
                    .is_some_and(|c| c.split_whitespace().any(|t| t == token))
            {
                return Some(el);
            }
            if let Some(found) = find_by_class_or_id(&el.children, token) {
                return Some(found);
            }
        }
    }
    None
}

fn collect_by_tag<'a>(nodes: &'a [Node], tag: &str, out: &mut Vec<&'a Element>) {
    for node in nodes {
        if let Node::Element(el) = node {
            if is_web_chrome(el) {
                continue;
            }
            if el.tag == tag {
                out.push(el);
            } else {
                collect_by_tag(&el.children, tag, out);
            }
        }
    }
}

fn score_containers<'a>(nodes: &'a [Node], best: &mut Option<(&'a Element, usize)>) {
    for node in nodes {
        if let Node::Element(el) = node {
            if is_web_chrome(el) {
                continue;
            }
            if matches!(el.tag.as_str(), "div" | "section" | "main" | "article") {
                let score = container_score(el);
                if score > best.map_or(0, |(_, s)| s) {
                    *best = Some((el, score));
                }
            }
            score_containers(&el.children, best);
        }
    }
}

fn container_score(el: &Element) -> usize {
    let mut stats = Stats::default();
    gather_stats(&el.children, false, &mut stats);
    if stats.total_chars < 60 {
        return 0;
    }
    let non_link = stats.total_chars.saturating_sub(stats.link_chars);
    if stats.link_chars * 2 > stats.total_chars && non_link < 200 {
        return 0;
    }
    let mut score = non_link + stats.commas * 12 + stats.paragraphs * 40;
    if has_positive_hint(el) {
        score = score.saturating_add(score / 2);
    }
    score
}

fn prose_score(el: &Element) -> usize {
    let mut stats = Stats::default();
    gather_stats(&el.children, false, &mut stats);
    let non_link = stats.total_chars.saturating_sub(stats.link_chars);
    non_link + stats.paragraphs * 30
}

#[derive(Default)]
struct Stats {
    total_chars: usize,
    link_chars: usize,
    paragraphs: usize,
    commas: usize,
}

fn gather_stats(nodes: &[Node], in_link: bool, stats: &mut Stats) {
    for node in nodes {
        match node {
            Node::Text(t) => {
                let cleaned = collapse_ws(t);
                let len = cleaned.chars().count();
                stats.total_chars += len;
                if in_link {
                    stats.link_chars += len;
                } else {
                    stats.commas += cleaned.matches([',', '،', '、']).count();
                }
            }
            Node::Element(el) => {
                if is_web_chrome(el) {
                    continue;
                }
                if el.tag == "p" && plain_text(&el.children).trim().chars().count() >= 25 {
                    stats.paragraphs += 1;
                }
                gather_stats(&el.children, in_link || el.tag == "a", stats);
            }
        }
    }
}

fn hint_tokens(el: &Element) -> Vec<String> {
    let mut out = Vec::new();
    for attr in ["class", "id"] {
        if let Some(val) = el.attr(attr) {
            for part in val.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
                if !part.is_empty() {
                    out.push(part.to_ascii_lowercase());
                }
            }
        }
    }
    out
}

fn has_positive_hint(el: &Element) -> bool {
    const GOOD: &[&str] = &[
        "article",
        "content",
        "entry",
        "main",
        "post",
        "story",
        "body",
        "prose",
        "mw-parser-output",
        "mw-content-text",
    ];
    hint_tokens(el)
        .iter()
        .any(|tok| GOOD.iter().any(|g| tok == g || tok.contains(g)))
}

fn has_chrome_hint(el: &Element) -> bool {
    const BAD_EXACT: &[&str] = &[
        "nav",
        "navbar",
        "navigation",
        "menu",
        "sidebar",
        "breadcrumb",
        "breadcrumbs",
        "footer",
        "header",
        "masthead",
        "cookie",
        "cookies",
        "consent",
        "share",
        "social",
        "related",
        "comments",
        "comment-list",
        "promo",
        "banner",
        "advert",
        "advertisement",
        "modal",
        "popup",
        "newsletter",
        "subscribe",
        "pagination",
        "pager",
        "noprint",
        "catlinks",
        "printfooter",
        "sitesub",
        "jump-to-nav",
        "mw-navigation",
        "mw-jump-link",
        "vector-header",
        "vector-column-start",
        "vector-page-toolbar",
    ];
    hint_tokens(el).iter().any(|tok| {
        BAD_EXACT.iter().any(|b| tok == b)
            || tok.starts_with("nav-")
            || tok.ends_with("-nav")
            || tok.starts_with("sidebar-")
            || tok.ends_with("-sidebar")
            || tok.starts_with("cookie-")
            || tok.starts_with("share-")
            || tok.starts_with("social-")
            || tok.starts_with("ad-")
            || tok.ends_with("-footer")
            || tok.ends_with("-header")
    })
}
