use std::env;
use std::path::Path;

fn print_usage(program: &str) {
    eprintln!("Usage: {} <url> [--csv=file]", program)
}

fn retrieve_event_data(url: Option<&str>, program: &str) -> Vec<Event> {
    let res = reqwest::blocking::get(url.unwrap_or_else(move || {
        eprintln!("Error: No URL provided!");
        print_usage(program);
        std::process::exit(2);
    }))
    .unwrap_or_else(|e| {
        eprintln!("HTTP-Request failed: {}", e);
        std::process::exit(1);
    });

    let result = res.text().unwrap_or(String::new());

    let html = scraper::Html::parse_document(&result);

    let html_div_container =
        scraper::Selector::parse("div.container > main > div.content > table > tbody > tr")
            .unwrap();
    let html_events = html.select(&html_div_container);

    let mut events: Vec<Event> = Vec::new();

    for html_event in html_events {
        let date = html_event
            .select(&scraper::Selector::parse("td > span.date").unwrap())
            .next()
            .map(|date| date.text().collect::<String>());

        let url = html_event
            .select(&scraper::Selector::parse("td > a").unwrap())
            .next()
            .and_then(|a| a.value().attr("href"))
            .map(str::to_owned);

        let name = html_event
            .select(&scraper::Selector::parse("td > a").unwrap())
            .next()
            .map(|name| name.text().collect::<String>());

        let event = Event { date, name, url };

        println!(
            "{:?} - {:?}",
            event.date.as_ref().unwrap(),
            event.name.as_ref().unwrap()
        );
        (&mut events).push(event);
    }

    events
}

fn write_csv(events: Vec<Event>, file_name: &str) {
    let path = Path::new(file_name);
    let mut writer = csv::Writer::from_path(path).unwrap();

    (&mut writer)
        .write_record(&["name", "date", "url"])
        .unwrap();

    for event in events {
        (&mut writer)
            .write_record(&[
                event.name.unwrap_or_default(),
                event.date.unwrap_or_default(),
                event.url.unwrap_or_default(),
            ])
            .unwrap();
    }

    (&mut writer).flush().unwrap();
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let program = args.get(0).map(|s| s.as_str()).unwrap_or("csd_scraper");

    let file_name = "csd_events.csv";
    let mut csv_output = false;
    let mut url = None;

    for arg in args.iter().skip(1) {
        if arg == "--csv" {
            csv_output = true;
        } else if !arg.starts_with("--") && url.is_none() {
            url = Some(arg.as_str());
        } else {
            eprintln!("Error: Unknown argument '{}'", arg);
            print_usage(program);
            std::process::exit(2);
        }
    }

    let events = retrieve_event_data(url, program);

    if csv_output {
        write_csv(events, file_name);
    }

    Ok(())
}

struct Event {
    date: Option<String>,
    name: Option<String>,
    url: Option<String>,
}
