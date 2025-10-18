use std::sync::LazyLock;
use std::time::Duration;
use reqwest::Client;

static REQUEST_HEADERS: &[(&str, &str)] = &[
    ("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36"),
    // ("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7"),
    // ("Accept-Language", "zh-CN,zh;q=0.9"),
    // ("Accept-Encoding", "gzip, deflate, br"),
    // ("Cookie", "__eoi=ID=6242f71652af085e:T=1747576101:RT=1760261792:S=AA-AfjYGHNaCrwfzOMvylIMy8dB9;MCMOD_SEED=hkc1t4s75t484j8duaadkq0jl6;"),
    // ("Dnt", "1"),
    // ("sec-ch-ua", "\"Chromium\";v=\"141\", \"Not?A_Brand\";v=\"8\""),
    // ("sec-ch-ua-mobile", "?0"),
    // ("sec-ch-ua-platform", "\"macOS\""),
    // ("Connection", "keep-alive"),
];

static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    let mut headers = reqwest::header::HeaderMap::new();
    for (key, value) in REQUEST_HEADERS {
        let name = reqwest::header::HeaderName::try_from(*key).unwrap();
        let val = reqwest::header::HeaderValue::from_str(*value).unwrap();
        headers.insert(name, val);
    }
    Client::builder()
        .default_headers(headers)
        .build()
        .unwrap()
});

pub async fn fetch_page(url: &str, sleep_deration: Duration) -> Option<String> {
    for time in 0..=2 {
        if time != 0 {
            println!("Retrying...({})", time)
        }

        let query = CLIENT.get(url).build().unwrap();
        match CLIENT.execute(query).await {
            Ok(response) => {
                if !response.status().is_success() {
                    println!("Failed to fetch {}: HTTP {}, retrying in 5 secs", url, response.status());
                    tokio::time::sleep(sleep_deration).await;
                    continue;
                }

                match response.text().await {
                    Ok(body) => {
                        tokio::time::sleep(sleep_deration).await;
                        return Some(body);
                    }
                    Err(e) => {
                        println!("Failed to read response body for {}: {}, retrying in 5 secs", url, e);
                        tokio::time::sleep(sleep_deration).await;
                        continue;
                    }
                }
            }
            Err(e) => {
                println!("Request error when fetching {}: {}, retrying in 5 secs", url, e);
                tokio::time::sleep(sleep_deration).await;
                continue;
            }
        }
    }

    None
}