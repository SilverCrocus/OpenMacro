//! Measures how well models estimate dishes from a menu's words, for Eat
//! out near me's Snap the menu (docs/EAT_OUT_NEAR_ME.md).
//!
//! Each chain menu OpenMacro has is typed out with its figures hidden, the
//! model estimates every dish as it would from a photo of the menu, and the
//! estimates are compared with the chain's published figures. It also
//! checks the picks: whether the three dishes the app would suggest from the
//! estimates are still good choices by the real figures.
//!
//! ```text
//! menu-eval run <chains dir> <out dir> --model provider:model[@effort]... [--keys <file>] [--base-url <url>] [--chain <id>]...
//! menu-eval report <chains dir> <out dir> [--chain <id>]...
//! ```
//!
//! API keys come from the environment or a file of `KEY=value` lines
//! (GEMINI_API_KEY, ANTHROPIC_API_KEY, OPENAI_API_KEY, OPENROUTER_API_KEY,
//! CUSTOM_API_KEY). `--base-url` is the address of a `custom:` model's
//! OpenAI-compatible API. Answers are saved in the out directory, so a rerun
//! only asks about menus not yet answered.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use openmacro_ai::menu::{Dish, match_dishes, menu_line, menu_request, parse_menu};
use openmacro_ai::{ModelChoice, Provider, error_message};
use openmacro_core::eat_out::{
    MEAL_SHARE, MIN_MEAL_DAY_SHARE, MIN_MEAL_SHARE, MenuChoice, suggest,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

type Result<T> = std::result::Result<T, String>;

/// Sections that are a meal in themselves: the app's list (MAINS in
/// openmacro-app's eat_out.rs).
const MAINS: [&str; 10] = [
    "Burgers",
    "Chicken",
    "Wraps & rolls",
    "Pizza",
    "Tacos & burritos",
    "Bowls & salads",
    "Breakfast",
    "Sushi",
    "Soups",
    "Sandwiches",
];

/// Most dishes typed out in one request, so long menus aren't cut short.
const PER_REQUEST: usize = 40;

/// Sections left out of the typed menus: the prompt asks the model to leave
/// out drinks and add-ons such as sauces.
const LEFT_OUT: [&str; 2] = ["Drinks", "Sauces"];

/// Items under this many kcal are left out too: a few calories off is a
/// huge share of almost nothing.
const MIN_KCAL: f64 = 20.0;

/// The day the picks are checked for: a 2,000 kcal target with all of it
/// left, so the meal's budget is 800 kcal.
const DAY_KCAL: f64 = 2_000.0;

/// A pick still counts as good if it's really a meal-sized main, within
/// this much of the meal's budget, with at least this share of the real
/// third-best pick's protein per calorie.
const BUDGET_SLACK: f64 = 1.1;
const DENSITY_SHARE: f64 = 0.8;

/// A published menu item.
#[derive(Debug, Clone)]
struct Item {
    name: String,
    category: String,
    serving: Option<String>,
    kcal: f64,
    protein_g: f64,
}

#[derive(Debug, Clone)]
struct Chain {
    id: String,
    name: String,
    items: Vec<Item>,
}

/// One model's answer about one chain's menu.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Answer {
    seconds: f64,
    result: std::result::Result<Vec<Dish>, String>,
    /// Tokens used over all of the menu's parts.
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    /// What the requests cost in US dollars, when the provider says
    /// (OpenRouter does).
    #[serde(default)]
    cost_usd: Option<f64>,
}

/// Tokens and cost of one request.
#[derive(Debug, Default, Clone, Copy)]
struct Usage {
    input: u64,
    output: u64,
    cost: Option<f64>,
}

/// The tokens and cost a provider reports in a reply.
fn usage(provider: Provider, reply: &Value) -> Usage {
    let n = |v: &Value| v.as_u64().unwrap_or(0);
    match provider {
        Provider::Gemini => {
            let u = &reply["usageMetadata"];
            Usage {
                input: n(&u["promptTokenCount"]),
                output: n(&u["candidatesTokenCount"]) + n(&u["thoughtsTokenCount"]),
                cost: None,
            }
        }
        Provider::Anthropic => Usage {
            input: n(&reply["usage"]["input_tokens"]),
            output: n(&reply["usage"]["output_tokens"]),
            cost: None,
        },
        Provider::OpenAi | Provider::OpenRouter | Provider::Custom => {
            let u = &reply["usage"];
            Usage {
                input: n(&u["prompt_tokens"]),
                output: n(&u["completion_tokens"]),
                cost: u["cost"].as_f64(),
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = match args.first().map(String::as_str) {
        Some("run") => run(&args[1..]),
        Some("report") => report(&args[1..]),
        _ => Err("usage: menu-eval run|report (see the source for options)".into()),
    };
    if let Err(message) = outcome {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}

fn options(args: &[String], name: &str) -> Vec<String> {
    args.windows(2)
        .filter(|w| w[0] == name)
        .map(|w| w[1].clone())
        .collect()
}

fn option(args: &[String], name: &str) -> Option<String> {
    options(args, name).pop()
}

/// The arguments that aren't options or options' values.
fn positionals(args: &[String]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
        } else if a.starts_with("--") {
            skip = true;
        } else {
            found.push(PathBuf::from(a));
        }
    }
    found
}

fn dirs(args: &[String]) -> Result<(PathBuf, PathBuf)> {
    match positionals(args).as_slice() {
        [chains, out] => Ok((chains.clone(), out.clone())),
        _ => Err("give the chains directory and the out directory".into()),
    }
}

/// The chain files in `dir`, or only those named with `--chain`.
fn chains(dir: &Path, args: &[String]) -> Result<Vec<Chain>> {
    let wanted = options(args, "--chain");
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    let mut found = Vec::new();
    for path in paths {
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let v: Value =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let id = v["id"].as_str().unwrap_or_default().to_string();
        if !wanted.is_empty() && !wanted.contains(&id) {
            continue;
        }
        let items = v["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| {
                Some(Item {
                    name: i["name"].as_str()?.to_string(),
                    category: i["category"].as_str()?.to_string(),
                    serving: i["serving"].as_str().map(str::to_string),
                    kcal: i["kj"].as_f64()? / 4.184,
                    protein_g: i["protein_g"].as_f64()?,
                })
            })
            .filter(|i: &Item| !LEFT_OUT.contains(&i.category.as_str()) && i.kcal >= MIN_KCAL)
            .collect();
        found.push(Chain {
            id,
            name: v["name"].as_str().unwrap_or_default().to_string(),
            items,
        });
    }
    if found.is_empty() {
        return Err(format!("no chain files found in {}", dir.display()));
    }
    Ok(found)
}

/// The chain's menu typed out by section, without figures, in parts of at
/// most [`PER_REQUEST`] dishes.
fn typed_menu(chain: &Chain) -> Vec<String> {
    // Even parts, so the last isn't a stray item or two the model may
    // rightly leave out as an add-on.
    let parts = chain.items.len().div_ceil(PER_REQUEST).max(1);
    let size = chain.items.len().div_ceil(parts).max(1);
    chain
        .items
        .chunks(size)
        .map(|part| {
            let mut text = format!("{}\n", chain.name);
            let mut section = "";
            for item in part {
                if item.category != section {
                    section = &item.category;
                    text.push_str(&format!("\n{section}\n"));
                }
                text.push_str(&menu_line(&item.name, item.serving.as_deref()));
                text.push('\n');
            }
            text
        })
        .collect()
}

fn keys(args: &[String]) -> Result<HashMap<Provider, String>> {
    let file = match option(args, "--keys") {
        Some(path) => fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?,
        None => String::new(),
    };
    let mut found = HashMap::new();
    for provider in Provider::ALL {
        let variable = provider.key_variable();
        let from_file = file.lines().find_map(|line| {
            let line = line.trim().trim_start_matches("export ").trim();
            let value = line
                .strip_prefix(variable)?
                .trim_start()
                .strip_prefix('=')?;
            Some(value.trim().trim_matches(['"', '\'']).to_string())
        });
        if let Some(key) = from_file
            .or_else(|| std::env::var(variable).ok())
            .filter(|k| !k.is_empty())
        {
            found.insert(provider, key);
        }
    }
    Ok(found)
}

/// Where a model's answer about a chain is saved.
fn answer_path(out: &Path, choice: &ModelChoice, chain: &str) -> PathBuf {
    // Distinct characters for each separator, so two specs can't share a
    // folder: "openrouter:a/b@low+freeform" → "openrouter_a~b-at-low-plus-freeform".
    let model = choice
        .spec()
        .replace(':', "_")
        .replace('/', "~")
        .replace('@', "-at-")
        .replace('+', "-plus-");
    let model: String = model
        .chars()
        .filter(|c| c.is_alphanumeric() || "._~-".contains(*c))
        .collect();
    out.join(model).join(format!("{chain}.json"))
}

/// Asks a model, retrying when rate limited or the service is busy.
fn ask(
    agent: &ureq::Agent,
    choice: &ModelChoice,
    key: &str,
    menu: &str,
) -> Result<(Vec<Dish>, Usage)> {
    let request = menu_request(choice, key, &[], Some(menu));
    let mut wait = Duration::from_secs(10);
    for attempt in 1.. {
        let mut builder = agent.post(&request.url);
        for (name, value) in &request.headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        let mut response = builder
            .send_json(&request.body)
            .map_err(|e| e.to_string())?;
        let status = response.status().as_u16();
        // Busy services often answer with a page rather than JSON, so the
        // status is checked first.
        if matches!(status, 429 | 500 | 502 | 503 | 504 | 529) && attempt < 6 {
            std::thread::sleep(wait);
            wait *= 2;
            continue;
        }
        let body = response
            .body_mut()
            .with_config()
            .limit(16 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| format!("HTTP {status}: {e}"))?;
        let reply: Value =
            serde_json::from_str(&body).map_err(|e| format!("HTTP {status}: {e}"))?;
        if status != 200 {
            return Err(format!(
                "HTTP {status}: {}",
                error_message(&reply).unwrap_or_else(|| reply.to_string())
            ));
        }
        let menu = parse_menu(choice.provider, &reply)?;
        if menu.cut_short {
            return Err("the answer was cut short".into());
        }
        return Ok((menu.dishes, usage(choice.provider, &reply)));
    }
    unreachable!()
}

/// Asks each model about every chain menu not yet answered.
fn run(args: &[String]) -> Result<()> {
    let (chains_dir, out) = dirs(args)?;
    let chains = chains(&chains_dir, args)?;
    let keys = keys(args)?;
    let base_url = option(args, "--base-url");
    let models = options(args, "--model");
    if models.is_empty() {
        return Err("name at least one --model provider:model".into());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(300)))
        .http_status_as_error(false)
        .build()
        .into();
    for spec in models {
        let mut choice =
            ModelChoice::parse(&spec).ok_or_else(|| format!("can't read the model {spec}"))?;
        // As the app asks: free-form where the provider's schemas aren't
        // reliable (see ModelChoice::new).
        choice.free_form |= !choice.provider.enforces_schema();
        if choice.provider == Provider::Custom {
            choice.base_url = Some(base_url.clone().ok_or("a custom: model needs --base-url")?);
        }
        let key = keys.get(&choice.provider).cloned().unwrap_or_default();
        if key.is_empty() && choice.provider != Provider::Custom {
            return Err(format!(
                "no key for {} (set {})",
                choice.provider.label(),
                choice.provider.key_variable()
            ));
        }
        for chain in &chains {
            let path = answer_path(&out, &choice, &chain.id);
            let saved: Option<Answer> = fs::read_to_string(&path)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok());
            if saved.is_some_and(|a| a.result.is_ok()) {
                continue;
            }
            let started = Instant::now();
            let mut dishes = Vec::new();
            let mut failed = None;
            let mut used = Usage::default();
            for part in typed_menu(chain) {
                match ask(&agent, &choice, &key, &part) {
                    Ok((found, u)) => {
                        dishes.extend(found);
                        used.input += u.input;
                        used.output += u.output;
                        used.cost = match (used.cost, u.cost) {
                            (Some(a), Some(b)) => Some(a + b),
                            (a, b) => a.or(b),
                        };
                    }
                    Err(e) => {
                        failed = Some(e);
                        break;
                    }
                }
            }
            if failed.is_none() && dishes.is_empty() {
                failed = Some("no dishes in the answer".into());
            }
            let answer = Answer {
                seconds: started.elapsed().as_secs_f64(),
                result: failed.map_or(Ok(dishes), Err),
                input_tokens: used.input,
                output_tokens: used.output,
                cost_usd: used.cost,
            };
            match &answer.result {
                Ok(d) => println!("{spec} {}: {} dishes", chain.id, d.len()),
                Err(e) => println!("{spec} {}: failed: {e}", chain.id),
            }
            fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            let json = serde_json::to_string_pretty(&answer).map_err(|e| e.to_string())?;
            fs::write(&path, json).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// How a model did on some menus.
#[derive(Debug, Default)]
struct Score {
    items: usize,
    /// Signed relative energy errors of the matched items.
    kcal_errors: Vec<f64>,
    /// Absolute protein errors in grams.
    protein_errors: Vec<f64>,
    /// Picks made from the estimates, and how many were good by the real figures.
    picks: usize,
    good_picks: usize,
    failed: usize,
    /// Menus answered, and the time, tokens and cost of answering them.
    menus: usize,
    seconds: f64,
    input_tokens: u64,
    output_tokens: u64,
    cost_usd: f64,
}

impl Score {
    fn add(&mut self, other: Score) {
        self.items += other.items;
        self.kcal_errors.extend(other.kcal_errors);
        self.protein_errors.extend(other.protein_errors);
        self.picks += other.picks;
        self.good_picks += other.good_picks;
        self.failed += other.failed;
        self.menus += other.menus;
        self.seconds += other.seconds;
        self.input_tokens += other.input_tokens;
        self.output_tokens += other.output_tokens;
        self.cost_usd += other.cost_usd;
    }
}

fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    if v.len() % 2 == 0 {
        (v[mid - 1] + v[mid]) / 2.0
    } else {
        v[mid]
    }
}

fn share(values: &[f64], test: impl Fn(f64) -> bool) -> f64 {
    values.iter().filter(|&&v| test(v)).count() as f64 / values.len().max(1) as f64
}

/// Compares a model's dishes with a chain's published items.
fn score(chain: &Chain, dishes: &[Dish]) -> Score {
    let names: Vec<&str> = chain.items.iter().map(|i| i.name.as_str()).collect();
    let found = match_dishes(&names, dishes);
    let mut score = Score {
        items: chain.items.len(),
        ..Score::default()
    };
    let mut matched = Vec::new();
    for (item, dish) in chain.items.iter().zip(&found) {
        let Some(dish) = dish.map(|d| &dishes[d]) else {
            continue;
        };
        score.kcal_errors.push((dish.kcal - item.kcal) / item.kcal);
        score
            .protein_errors
            .push((dish.protein_g - item.protein_g).abs());
        matched.push((item, dish));
    }
    let (good, picks) = check_picks(&matched);
    score.good_picks = good;
    score.picks = picks;
    score
}

/// The app's top three picks from the estimates, and how many of them are
/// good choices by the published figures.
fn check_picks(matched: &[(&Item, &Dish)]) -> (usize, usize) {
    let estimated: Vec<MenuChoice> = matched
        .iter()
        .map(|(_, d)| MenuChoice {
            kcal: d.kcal,
            protein_g: d.protein_g,
            main: d.is_main(),
            by_the_slice: false,
        })
        .collect();
    let real: Vec<MenuChoice> = matched
        .iter()
        .map(|(i, _)| MenuChoice {
            kcal: i.kcal,
            protein_g: i.protein_g,
            main: MAINS.contains(&i.category.as_str()),
            by_the_slice: false,
        })
        .collect();
    let ours = suggest(&estimated, DAY_KCAL, DAY_KCAL, 3);
    let best = suggest(&real, DAY_KCAL, DAY_KCAL, 3);
    let density = |c: &MenuChoice| c.protein_g / c.kcal;
    let Some(third) = best.picks().last().map(|p| density(&real[p.index])) else {
        return (0, 0);
    };
    // The meal's budget and the least a meal is, as `suggest` works them out
    // with all of the day left.
    let meal = DAY_KCAL * MEAL_SHARE;
    let least = (meal * MIN_MEAL_SHARE).min(DAY_KCAL * MIN_MEAL_DAY_SHARE);
    let good = ours
        .picks()
        .iter()
        .filter(|p| {
            let c = &real[p.index];
            c.main
                && c.kcal >= least
                && c.kcal <= meal * BUDGET_SLACK
                && density(c) >= third * DENSITY_SHARE
        })
        .count();
    (good, ours.picks().len())
}

fn report(args: &[String]) -> Result<()> {
    let (chains_dir, out) = dirs(args)?;
    let chains = chains(&chains_dir, args)?;
    let mut models: Vec<PathBuf> = fs::read_dir(&out)
        .map_err(|e| format!("{}: {e}", out.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    models.sort();
    let mut totals = Vec::new();
    let mut details = Vec::new();
    for dir in models {
        let model = dir.file_name().unwrap().to_string_lossy().to_string();
        let mut total = Score::default();
        let mut rows = BTreeMap::new();
        for chain in &chains {
            let path = dir.join(format!("{}.json", chain.id));
            let Some(answer) = fs::read_to_string(&path)
                .ok()
                .and_then(|t| serde_json::from_str::<Answer>(&t).ok())
            else {
                continue;
            };
            let mut s = match &answer.result {
                Ok(dishes) => score(chain, dishes),
                Err(_) => Score {
                    items: chain.items.len(),
                    failed: 1,
                    ..Score::default()
                },
            };
            if answer.result.is_ok() {
                s.menus = 1;
                s.seconds = answer.seconds;
                s.input_tokens = answer.input_tokens;
                s.output_tokens = answer.output_tokens;
                s.cost_usd = answer.cost_usd.unwrap_or(0.0);
            }
            rows.insert(chain.id.clone(), row(&s));
            total.add(s);
        }
        for (chain, cells) in rows {
            details.push(format!("| {model} | {chain} | {cells} |"));
        }
        totals.push((model, total));
    }
    let header = "| Dishes matched | Energy within 10% | Within 20% | Median energy error | Bias | Median protein error | Good picks |";
    let rule = "|---|---|---|---|---|---|---|";
    println!("Energy errors are the estimate's, against the chain's published figure.\n");
    println!("| Model {header} Seconds per menu | Tokens per menu (in/out) | Cost of all menus |");
    println!("|---{rule}---|---|---|");
    for (model, t) in &totals {
        let menus = t.menus.max(1) as f64;
        let cost = if t.cost_usd > 0.0 {
            format!("${:.3}", t.cost_usd)
        } else {
            "not reported".to_string()
        };
        println!(
            "| {model} | {} | {:.0} | {:.0}/{:.0} | {cost} |",
            row(t),
            t.seconds / menus,
            t.input_tokens as f64 / menus,
            t.output_tokens as f64 / menus,
        );
    }
    println!("\n| Model | Chain {header}");
    println!("|---|---{rule}");
    for line in details {
        println!("{line}");
    }
    Ok(())
}

fn row(s: &Score) -> String {
    let abs: Vec<f64> = s.kcal_errors.iter().map(|e| e.abs()).collect();
    format!(
        "{}/{}{} | {:.0}% | {:.0}% | {:.0}% | {:+.0}% | {:.0} g | {}/{} |",
        s.kcal_errors.len(),
        s.items,
        if s.failed > 0 { " (failed)" } else { "" },
        share(&abs, |e| e <= 0.10) * 100.0,
        share(&abs, |e| e <= 0.20) * 100.0,
        median(&abs) * 100.0,
        median(&s.kcal_errors) * 100.0,
        median(&s.protein_errors),
        s.good_picks,
        s.picks,
    )
    .trim_end_matches(" |")
    .to_string()
}
