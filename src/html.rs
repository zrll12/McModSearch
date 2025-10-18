use std::fs;
use scraper::{Html, Selector};
use crate::model::ModDetailPage;

pub fn decode_search_page(html: &str) -> Option<String> {
    let document = Html::parse_document(html);
    let selector = Selector::parse(".result-item").ok()?;

    let cover_card = document.select(&selector).next()?;
    let selector = Selector::parse(".head > a").ok()?;

    let link_elem = cover_card.select(&selector).next()?;
    let link = link_elem.value().attr("href")?;

    Some(link.to_string())
}

pub fn decode_detail_page(html: &str, mod_id: u32) -> Option<ModDetailPage> {
    let document = Html::parse_document(html);

    let name_selector = Selector::parse(".class-title > h3").ok()?;
    let mod_name_elem = document.select(&name_selector).next()?;
    let mod_name = mod_name_elem.inner_html();

    let tags_selector = Selector::parse(".col-lg-12.tag a").ok()?;
    let mut tags = vec![];
    for a in document.select(&tags_selector) {
        let name = a.text().collect::<String>().trim().to_string();
        tags.push(name);
    }

    let selector = Selector::parse("li.col-lg-4").unwrap();
    let mut need_server = false;
    let mut need_client = false;
    for li in document.select(&selector) {
        let text = li.text().collect::<String>().trim().to_string();
        if text.starts_with("运行环境") {
            if text.contains("客户端需装") {
                need_client = true;
            }
            if text.contains("服务端需装") {
                need_server = true;
            }
        }
    }

    let detail = ModDetailPage {
        mod_id,
        mod_name: mod_name.trim().to_string(),
        tags,
        need_server,
        need_client,
    };
    Some(detail)
}

#[test]
fn test_decode_search_page() {
    let file = fs::read_to_string("test_case/search.html").unwrap();

    let result = decode_search_page(&file);
    assert_eq!(result.unwrap(), "https://www.mcmod.cn/class/2157.html");
}

#[test]
fn test_decode_detail_page() {
    let file = fs::read_to_string("test_case/detail.html").unwrap();

    let result = decode_detail_page(&file, 0).unwrap();
    assert_eq!(result.mod_name, "Connected Glass");
    assert_eq!(result.tags, vec!["玻璃", "纹理"]);
    assert_eq!(result.mod_id, 0);
    assert!(result.need_server);
    assert!(result.need_client);
}