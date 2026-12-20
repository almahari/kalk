use super::{Answer, Unit};
use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

const URLS: [&str; 2] = [
    "https://cdn.jsdelivr.net/npm/@fawazahmed0/currency-api@latest/v1/currencies/usd.json",
    "https://latest.currency-api.pages.dev/v1/currencies/usd.json",
];
const LIMIT: u64 = 256 * 1024;

pub(super) struct Snapshot {
    date: String,
    quotes: HashMap<String, f64>,
}
impl Snapshot {
    fn parse(json: &str) -> Option<Self> {
        let data: serde_json::Value = serde_json::from_str(json).ok()?;
        let date = data.get("date")?.as_str()?;
        if date.len() != 10
            || !date.bytes().enumerate().all(|(i, b)| {
                if i == 4 || i == 7 {
                    b == b'-'
                } else {
                    b.is_ascii_digit()
                }
            })
        {
            return None;
        }
        let mut quotes = HashMap::new();
        for (code, val) in data.get("usd")?.as_object()? {
            let rate = val.as_f64()?;
            if !rate.is_normal()
                || rate <= 0.
                || code.is_empty()
                || !code.bytes().all(|b| b.is_ascii_alphanumeric())
            {
                return None;
            }
            quotes.insert(code.to_ascii_uppercase(), rate);
        }
        if quotes.len() < 200
            || quotes.get("USD") != Some(&1.)
            || !quotes.contains_key("EUR")
            || !quotes.contains_key("BTC")
        {
            return None;
        }
        Some(Self {
            date: date.to_string(),
            quotes,
        })
    }
    pub(super) fn lookup(&self, s: &str) -> Option<Unit> {
        let code = match s {
            "$" | "dollar" | "dollars" => "USD",
            "€" | "euro" | "euros" => "EUR",
            "£" => "GBP",
            "¥" => "JPY",
            "₹" => "INR",
            "₿" | "bitcoin" | "bitcoins" => "BTC",
            "ether" | "ethereum" => "ETH",
            "pi" | "e" | "theta" => return None,
            _ => s,
        }
        .to_ascii_uppercase();
        let scale = 1. / self.quotes.get(&code)?;
        Some(Unit::new([0, 0, 0, 0, 0, 0, 0, 1], scale, &code))
    }
}
struct State {
    data: Arc<Snapshot>,
    source: &'static str,
    message: &'static str,
}
pub(super) struct Rates {
    path: PathBuf,
    state: Arc<Mutex<State>>,
    stop: Option<mpsc::Sender<()>>,
}

impl Rates {
    pub(super) fn new(dir: PathBuf) -> Self {
        let path = dir.join("rates-usd.json");
        let bundled =
            Snapshot::parse(include_str!("usd.json")).expect("invalid bundled currency data");
        let cached = fs::metadata(&path)
            .ok()
            .filter(|m| m.is_file() && m.len() <= LIMIT)
            .and_then(|_| fs::read_to_string(&path).ok())
            .and_then(|json| Snapshot::parse(&json))
            .filter(|s| s.date >= bundled.date);
        let (data, source) = if let Some(cache) = cached {
            (cache, "cached")
        } else {
            (bundled, "bundled")
        };
        Self {
            path,
            state: Arc::new(Mutex::new(State {
                data: Arc::new(data),
                source,
                message: "offline",
            })),
            stop: None,
        }
    }
    pub(super) fn snapshot(&self) -> Arc<Snapshot> {
        self.state.lock().unwrap().data.clone()
    }
    pub(super) fn status(&self) -> String {
        let s = self.state.lock().unwrap();
        format!(
            "{} rates · {} · {} · {}",
            s.data.quotes.len(),
            s.data.date,
            s.source,
            s.message
        )
    }
    pub(super) fn enable(&mut self, online: bool) -> Answer<()> {
        if online == self.stop.is_some() {
            return Ok(());
        }
        if !online {
            let mut state = self.state.lock().unwrap();
            self.stop.take();
            state.message = "offline";
            return Ok(());
        }
        let (tx, rx) = mpsc::channel();
        let path = self.path.clone();
        let state = self.state.clone();
        thread::Builder::new()
            .name("kalk-rates".into())
            .spawn(move || {
                loop {
                    {
                        let mut s = state.lock().unwrap();
                        if rx
                            .try_recv()
                            .is_err_and(|e| e == mpsc::TryRecvError::Disconnected)
                        {
                            break;
                        }
                        s.message = "checking";
                    }
                    let result = URLS.into_iter().find_map(|url| {
                        if matches!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected)) {
                            return None;
                        }
                        fetch(url)
                    });
                    {
                        let mut s = state.lock().unwrap();
                        if matches!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected)) {
                            break;
                        }
                        if let Some((data, json)) = result.filter(|(d, _)| d.date >= s.data.date) {
                            s.data = Arc::new(data);
                            s.source = "online";
                            s.message = if save(&path, &json).is_ok() {
                                "hourly checks"
                            } else {
                                "cache write failed"
                            };
                        } else {
                            s.message = "update failed · retry in 1h";
                        }
                    }
                    if !matches!(
                        rx.recv_timeout(Duration::from_secs(3600)),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    ) {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        self.stop = Some(tx);
        Ok(())
    }
}
fn fetch(url: &str) -> Option<(Snapshot, String)> {
    let config = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(12)))
        .build();
    let mut response = ureq::Agent::new_with_config(config).get(url).call().ok()?;
    let json = response
        .body_mut()
        .with_config()
        .limit(LIMIT)
        .read_to_string()
        .ok()?;
    Some((Snapshot::parse(&json)?, json))
}
fn save(path: &Path, json: &str) -> std::io::Result<()> {
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(json.as_bytes())?;
    file.persist(path)?;
    Ok(())
}
