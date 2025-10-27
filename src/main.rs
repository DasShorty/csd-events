use std::path::Path;

fn main() -> std::io::Result<()> {
    let url = "https://www.csd-termine.de/2026";

    let res = reqwest::blocking::get(url).unwrap_or_else(|e| {
        eprintln!("HTTP-Request fehlgeschlagen: {}", e);
        std::process::exit(1);
    });

    println!("Status: {}", res.status().as_str());

    let result = res.text().unwrap_or(String::new());

    let html = scraper::Html::parse_document(&result);

    let html_div_container = scraper::Selector::parse("div.container > main > div.content > table > tbody > tr").unwrap();
    let html_events = html.select(&html_div_container);

    let mut events: Vec<Event> = Vec::new();

    for html_event in html_events {

        let date = html_event.select(&scraper::Selector::parse("td > span.date").unwrap())
            .next()
            .map(|date| date.text().collect::<String>());

        let url = html_event.select(&scraper::Selector::parse("td > a").unwrap())
            .next()
            .and_then(|a| a.value().attr("href"))
            .map(str::to_owned);

        let name = html_event.select(&scraper::Selector::parse("td > a").unwrap())
            .next()
            .map(|name| name.text().collect::<String>());

        let event = Event {
            date,
            name,
            url
        };

        println!("{:?} - {:?}", event.date.as_ref().unwrap(), event.name.as_ref().unwrap());
        (&mut events).push(event);


    }

    let path = Path::new("csd_events.csv");
    let mut writer = csv::Writer::from_path(path)?;

    (&mut writer).write_record(&["name", "date", "url"])?;

    for event in events {
        (&mut writer).write_record(&[
            event.name.unwrap_or_default(),
            event.date.unwrap_or_default(),
            event.url.unwrap_or_default()
        ])?;
    }

    (&mut writer).flush()?;

    Ok(())
}

struct Event {
    date: Option<String>,
    name: Option<String>,
    url: Option<String>
}
