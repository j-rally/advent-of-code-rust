//! Day-to-day helper for solving new puzzles. Cross-platform, and a separate crate from the
//! solutions so it keeps working while the current day does not compile. Used through the cargo
//! aliases in `.cargo/config.toml`:
//!
//! * `cargo start [YEAR DAY]` — waits for the puzzle to unlock if needed, creates and registers
//!   `src/yearYYYY/dayDD.rs` from a template (with the first example pre-filled), downloads the
//!   input and puzzle text, then opens the editor and browser.
//! * `cargo today` — runs the current day's solution and checks it against known answers.
//! * `cargo submit PART [ANSWER] [-y]` — submits an answer (computed by running the solution when
//!   omitted) and records it in `input/yearYYYY/dayDD.answer` when correct.
//!
//! Configuration (environment variables):
//! * `AOC_SESSION` — adventofcode.com session cookie. Alternatively put it in `.aoc-session`
//!   in the repository root (gitignored).
//! * `AOC_EDITOR` — command used to open files, e.g. `rider` or `open -na Rider.app --args`.
//!   Defaults to the platform opener.
//! * `AOC_BROWSER=0` — don't open the puzzle page in the browser.
//! * `AOC_USER_AGENT` — User-Agent sent to adventofcode.com.
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Puzzles unlock at midnight US Eastern (UTC-5; AoC doesn't observe daylight saving in December).
const UNLOCK_OFFSET_SECS: i64 = 5 * 3600;
const STATE_FILE: &str = "input/.current";

fn main() -> ExitCode {
    // All paths are relative to the repository root, wherever cargo was invoked from.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Err(e) = env::set_current_dir(&root) {
        eprintln!("error: can't enter {}: {e}", root.display());
        return ExitCode::FAILURE;
    }
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("start") => start(&args[1..]),
        Some("submit") => submit(&args[1..]),
        Some("today") => today(&args[1..]),
        _ => Err("usage: aoc-tool start [YEAR DAY] | submit PART [ANSWER] [-y] | today".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

type Result<T> = std::result::Result<T, String>;

// ---------------------------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------------------------

fn start(args: &[String]) -> Result<()> {
    let (year, day) = match args {
        [y, d, ..] => (parse_num(y)?, parse_num(d)?),
        [] => default_target(now(), |y, d| day_path(y, d).exists()),
        _ => return Err("usage: cargo start [YEAR DAY]".into()),
    };
    if day == 0 || day > days_in_year(year) {
        return Err(format!("{year} has no day {day}"));
    }

    wait_for_unlock(year, day);

    let path = day_path(year, day);
    let puzzle = fetch(&puzzle_url(year, day), None);
    let page = puzzle.as_deref().map(article_text).unwrap_or_default();
    if !path.exists() {
        let title = puzzle.as_deref().and_then(title).unwrap_or_default();
        let example = puzzle
            .as_deref()
            .and_then(first_example)
            .unwrap_or_default();
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&path, template(day, &title, &example)).map_err(|e| e.to_string())?;
        println!("created {}", path.display());
    }
    for (file, name) in [
        ("src/lib.rs", "library"),
        ("src/main.rs", "run"),
        ("benches/benchmark.rs", "benchmark"),
    ] {
        let text = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        let updated = register(&text, name, year, day);
        if updated != text {
            fs::write(file, updated).map_err(|e| e.to_string())?;
        }
    }

    let input_dir = PathBuf::from(format!("input/year{year}"));
    fs::create_dir_all(&input_dir).map_err(|e| e.to_string())?;
    if !page.is_empty() {
        fs::write(input_dir.join(format!("day{day:02}.md")), &page).map_err(|e| e.to_string())?;
    }
    let input_path = input_dir.join(format!("day{day:02}.txt"));
    if !input_path.exists() {
        match session() {
            Some(cookie) => {
                // The input can lag the unlock by a moment; retry briefly.
                let mut input = None;
                for attempt in 0..10 {
                    input = fetch(&format!("{}/input", puzzle_url(year, day)), Some(&cookie));
                    if input.is_some() {
                        break;
                    }
                    if attempt == 0 {
                        println!("input not available yet, retrying…");
                    }
                    sleep(Duration::from_secs(2));
                }
                let input = input.ok_or("could not download input (is AOC_SESSION valid?)")?;
                fs::write(&input_path, input).map_err(|e| e.to_string())?;
                println!("downloaded {}", input_path.display());
            }
            None => println!(
                "no AOC_SESSION set: put your input in {}",
                input_path.display()
            ),
        }
    }

    fs::write(STATE_FILE, format!("{year} {day}\n")).map_err(|e| e.to_string())?;

    open_in_editor(&[&path, &input_dir.join(format!("day{day:02}.md"))]);
    if env::var("AOC_BROWSER").as_deref() != Ok("0") {
        open_with_system(&puzzle_url(year, day));
    }
    println!("ready: {year} day {day}. `cargo today` to run, `cargo submit 1` to submit.");
    Ok(())
}

fn today(_args: &[String]) -> Result<()> {
    let (year, day) = current()?;
    let status = Command::new(env::var("CARGO").unwrap_or("cargo".into()))
        .args(["run", "--release", "-q", "--bin", "aoc", "--"])
        .arg(format!("year{year}::day{day:02}"))
        .arg("--check")
        .status()
        .map_err(|e| e.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "solution failed".into())
}

fn submit(args: &[String]) -> Result<()> {
    let yes = args.iter().any(|a| a == "-y");
    let positional: Vec<&String> = args.iter().filter(|a| *a != "-y").collect();
    let part: u32 = match positional.first() {
        Some(p) => parse_num(p)?,
        None => return Err("usage: cargo submit PART [ANSWER] [-y]".into()),
    };
    if part != 1 && part != 2 {
        return Err("PART must be 1 or 2".into());
    }
    let (year, day) = current()?;
    let answer = match positional.get(1) {
        Some(a) => a.to_string(),
        None => run_solution(year, day, part)?,
    };
    let cookie = session().ok_or("set AOC_SESSION (or create .aoc-session) to submit")?;

    if !yes {
        print!("Submit {answer:?} for {year} day {day} part {part}? [Y/n] ");
        io::stdout().flush().ok();
        let mut line = String::new();
        io::stdin().read_line(&mut line).ok();
        if line.trim().eq_ignore_ascii_case("n") {
            return Ok(());
        }
    }

    let url = format!("{}/answer", puzzle_url(year, day));
    let body = format!("level={part}&answer={}", form_encode(&answer));
    let response = agent()
        .post(&url)
        .set("Cookie", &format!("session={cookie}"))
        .set("Content-Type", "application/x-www-form-urlencoded")
        .send_string(&body)
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let text = article_text(&response);
    println!("{text}");

    if text.contains("That's the right answer") {
        let file = format!("input/year{year}/day{day:02}.answer");
        let mut answers: Vec<String> = fs::read_to_string(&file)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect();
        answers.resize(answers.len().max(part as usize), String::new());
        answers[part as usize - 1] = answer;
        fs::write(&file, answers.join("\n") + "\n").map_err(|e| e.to_string())?;
        // Part two's description only appears once part one is solved.
        if let Some(page) = fetch(&puzzle_url(year, day), Some(&cookie)) {
            fs::write(
                format!("input/year{year}/day{day:02}.md"),
                article_text(&page),
            )
            .ok();
            if part == 1 {
                println!("part 2 description saved to input/year{year}/day{day:02}.md");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

fn parse_num(s: &str) -> Result<u32> {
    s.trim_start_matches("year")
        .trim_start_matches("day")
        .parse()
        .map_err(|_| format!("not a number: {s}"))
}

fn days_in_year(year: u32) -> u32 {
    if year >= 2025 {
        12
    } else {
        25
    }
}

fn day_path(year: u32, day: u32) -> PathBuf {
    PathBuf::from(format!("src/year{year}/day{day:02}.rs"))
}

fn puzzle_url(year: u32, day: u32) -> String {
    format!("https://adventofcode.com/{year}/day/{day}")
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn unlock_time(year: u32, day: u32) -> i64 {
    days_from_civil(year as i64, 12, day as i64) * 86_400 + UNLOCK_OFFSET_SECS
}

/// Picks the puzzle `cargo start` should open: today's puzzle if it is out and not started yet,
/// otherwise the next one to unlock.
fn default_target(now: i64, started: impl Fn(u32, u32) -> bool) -> (u32, u32) {
    let (y, m, d) = civil_from_days((now - UNLOCK_OFFSET_SECS).div_euclid(86_400));
    let year = y as u32;
    if m < 12 {
        return (year, 1);
    }
    let day = d as u32;
    if day <= days_in_year(year) && !started(year, day) {
        return (year, day);
    }
    if day < days_in_year(year) {
        (year, day + 1)
    } else {
        (year + 1, 1)
    }
}

fn wait_for_unlock(year: u32, day: u32) {
    let unlock = unlock_time(year, day);
    loop {
        let left = unlock - now();
        if left <= 0 {
            if left > -5 {
                println!();
            }
            return;
        }
        let (h, m, s) = (left / 3600, left / 60 % 60, left % 60);
        print!("\r{year} day {day} unlocks in {h:02}:{m:02}:{s:02} ");
        io::stdout().flush().ok();
        sleep(Duration::from_millis(if left > 2 { 1000 } else { 250 }));
    }
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn current() -> Result<(u32, u32)> {
    let state =
        fs::read_to_string(STATE_FILE).map_err(|_| "no current day: run `cargo start` first")?;
    let mut it = state.split_whitespace().map(parse_num);
    match (it.next(), it.next()) {
        (Some(Ok(y)), Some(Ok(d))) => Ok((y, d)),
        _ => Err(format!("{STATE_FILE} is malformed")),
    }
}

fn session() -> Option<String> {
    env::var("AOC_SESSION")
        .ok()
        .or_else(|| fs::read_to_string(".aoc-session").ok())
        .map(|s| s.trim().trim_start_matches("session=").to_string())
        .filter(|s| !s.is_empty())
}

fn agent() -> ureq::Agent {
    let ua = env::var("AOC_USER_AGENT")
        .unwrap_or_else(|_| "aoc-tool (github.com/jkryspin/advent-of-code-rust)".into());
    ureq::AgentBuilder::new()
        .user_agent(&ua)
        .timeout(Duration::from_secs(30))
        .build()
}

fn fetch(url: &str, cookie: Option<&str>) -> Option<String> {
    let mut request = agent().get(url);
    if let Some(c) = cookie.map(str::to_string).or_else(session) {
        request = request.set("Cookie", &format!("session={c}"));
    }
    request.call().ok()?.into_string().ok()
}

fn form_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Runs the solution and extracts the printed answer for `part`.
fn run_solution(year: u32, day: u32, part: u32) -> Result<String> {
    let output = Command::new(env::var("CARGO").unwrap_or("cargo".into()))
        .args(["run", "--release", "-q", "--bin", "aoc", "--"])
        .arg(format!("year{year}::day{day:02}"))
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    let prefix = format!("Part {part}: ");
    stdout
        .lines()
        .find_map(|l| l.trim().strip_prefix(&prefix))
        .and_then(|rest| rest.rsplit_once(" (").map(|(answer, _)| answer.to_string()))
        .ok_or_else(|| format!("couldn't find part {part} in output:\n{stdout}"))
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn decode_entities(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Plain-text rendering of every `<article>` on a puzzle (or answer) page.
fn article_text(page: &str) -> String {
    let mut out = String::new();
    let mut rest = page;
    while let Some(start) = rest.find("<article") {
        let body = &rest[start..];
        let end = body.find("</article>").unwrap_or(body.len());
        let html = &body[..end];
        let html = html
            .replace("</p>", "\n\n")
            .replace("</pre>", "\n")
            .replace("<li>", "- ")
            .replace("</li>", "\n")
            .replace("</h2>", "\n\n");
        let mut text = String::new();
        let mut in_tag = false;
        for c in html.chars() {
            match c {
                '<' => in_tag = true,
                '>' if in_tag => in_tag = false,
                _ if !in_tag => text.push(c),
                _ => {}
            }
        }
        out.push_str(decode_entities(text.trim()).as_str());
        out.push_str("\n\n");
        rest = &body[end..];
    }
    if out.is_empty() {
        out = page.chars().take(500).collect();
    }
    out.trim_end().to_string() + "\n"
}

fn title(page: &str) -> Option<String> {
    let start = page.find("<h2>")? + 4;
    let end = start + page[start..].find("</h2>")?;
    let h2 = decode_entities(&page[start..end]);
    // "--- Day 1: Title ---" -> "Title"
    let t = h2.trim_matches(|c| c == '-' || c == ' ');
    Some(t.split_once(": ").map_or(t, |(_, t)| t).to_string())
}

/// The first `<pre><code>` block, which is almost always the example input.
fn first_example(page: &str) -> Option<String> {
    let start = page.find("<pre><code>")? + "<pre><code>".len();
    let end = start + page[start..].find("</code></pre>")?;
    let code = &page[start..end];
    let mut text = String::new();
    let mut in_tag = false;
    for c in code.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    Some(decode_entities(&text))
}

fn template(day: u32, title: &str, example: &str) -> String {
    let title = if title.is_empty() { "TBD" } else { title };
    let hashes = "#".repeat(
        (1..)
            .find(|&n| !example.contains(&format!("\"{}", "#".repeat(n))))
            .unwrap(),
    );
    format!(
        r#"//! # Day {day}: {title}

pub fn part1(input: &str) -> u64 {{
    let _ = input;
    0
}}

pub fn part2(input: &str) -> u64 {{
    let _ = input;
    0
}}

#[cfg(test)]
mod tests {{
    use super::*;

    const EXAMPLE: &str = r{hashes}"{example}"{hashes};

    #[test]
    #[ignore = "fill in the expected example answer"]
    fn part1_example() {{
        assert_eq!(part1(EXAMPLE), 0);
    }}

    #[test]
    #[ignore = "fill in the expected example answer"]
    fn part2_example() {{
        assert_eq!(part2(EXAMPLE), 0);
    }}
}}
"#
    )
}

/// Adds `dayDD` to the `name!(yearYYYY …);` invocation in `text`, creating the invocation (and the
/// `.chain(yearYYYY())` entry in `main.rs`) when the year is new. Idempotent.
fn register(text: &str, name: &str, year: u32, day: u32) -> String {
    let day_ident = format!("day{day:02}");
    let header = format!("{name}!(year{year}");
    if let Some(start) = text.find(&header) {
        let end = start
            + text[start..]
                .find(");")
                .expect("unterminated macro invocation");
        let block = &text[start..end];
        let listed = block
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|w| w == day_ident);
        if listed {
            return text.to_string();
        }
        let trimmed = block.trim_end();
        let sep = if trimmed.ends_with(',') {
            " "
        } else if trimmed.ends_with('"') || trimmed == header {
            "\n    "
        } else {
            ", "
        };
        let mut out = text.to_string();
        out.replace_range(start + trimmed.len()..end, &format!("{sep}{day_ident}\n"));
        return out;
    }

    let mut out = text.trim_end().to_string();
    match name {
        "library" => out.push_str(&format!(
            "\n\nlibrary!(year{year} \"Advent of Code {year}\"\n    {day_ident}\n);\n"
        )),
        _ => out.push_str(&format!("\n\n{name}!(year{year}\n    {day_ident}\n);\n")),
    }
    if name == "run" {
        let chain = format!(".chain(year{year}())");
        if !out.contains(&chain) {
            let last = out
                .rfind(".chain(year")
                .expect("no .chain(...) list in main.rs");
            let line_end = last + out[last..].find('\n').unwrap();
            let indent: String = out[..last]
                .rsplit('\n')
                .next()
                .unwrap_or("")
                .chars()
                .take_while(|c| c.is_whitespace())
                .collect();
            out.insert_str(line_end + 1, &format!("{indent}{chain}\n"));
        }
    }
    out
}

fn open_in_editor(files: &[&Path]) {
    let files: Vec<&Path> = files.iter().copied().filter(|f| f.exists()).collect();
    match env::var("AOC_EDITOR") {
        Ok(cmd) if !cmd.trim().is_empty() => {
            let mut parts = cmd.split_whitespace();
            let program = parts.next().unwrap();
            if let Err(e) = Command::new(program).args(parts).args(&files).spawn() {
                eprintln!("couldn't run AOC_EDITOR ({cmd}): {e}");
            }
        }
        _ => {
            for f in files {
                open_with_system(&f.display().to_string());
            }
        }
    }
}

fn open_with_system(target: &str) {
    let result = if cfg!(target_os = "macos") {
        Command::new("open").arg(target).spawn()
    } else if cfg!(windows) {
        Command::new("cmd")
            .args(["/C", "start", "", target])
            .spawn()
    } else {
        Command::new("xdg-open").arg(target).spawn()
    };
    if let Err(e) = result {
        eprintln!("couldn't open {target}: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i64, m: i64, d: i64, h: i64, min: i64) -> i64 {
        days_from_civil(y, m, d) * 86_400 + h * 3600 + min * 60
    }

    #[test]
    fn calendar_round_trip() {
        for z in -1000..100_000 {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
        assert_eq!(civil_from_days(0), (1970, 1, 1));
    }

    #[test]
    fn unlocks_at_midnight_eastern() {
        assert_eq!(unlock_time(2026, 1), at(2026, 12, 1, 5, 0));
    }

    #[test]
    fn picks_default_target() {
        let none = |_, _| false;
        // November: wait for day 1.
        assert_eq!(default_target(at(2026, 11, 30, 23, 0), none), (2026, 1));
        // 04:59 UTC on Dec 1 is still Nov 30 in Eastern time.
        assert_eq!(default_target(at(2026, 12, 1, 4, 59), none), (2026, 1));
        // Dec 3 evening, day 3 not started: day 3.
        assert_eq!(default_target(at(2026, 12, 3, 23, 0), none), (2026, 3));
        // ...but if day 3 is already started, wait for day 4.
        assert_eq!(
            default_target(at(2026, 12, 3, 23, 0), |_, d| d == 3),
            (2026, 4)
        );
        // After the last day, look to next year.
        assert_eq!(default_target(at(2026, 12, 20, 12, 0), none), (2027, 1));
        assert_eq!(default_target(at(2024, 12, 25, 12, 0), none), (2024, 25));
    }

    #[test]
    fn registers_days() {
        let lib = "library!(year2025 \"x\"\n    day01, day02\n);\n";
        let out = register(lib, "library", 2025, 3);
        assert!(out.contains("day01, day02, day03\n);"), "{out}");
        assert_eq!(register(&out, "library", 2025, 3), out);

        let main = "    let s = empty()\n        .chain(year2025())\n        .filter(x);\n\nrun!(year2025\n    day01\n);\n";
        let out = register(main, "run", 2026, 1);
        assert!(
            out.contains("        .chain(year2025())\n        .chain(year2026())\n"),
            "{out}"
        );
        assert!(out.ends_with("run!(year2026\n    day01\n);\n"), "{out}");
        let out2 = register(&out, "run", 2026, 2);
        assert!(
            out2.ends_with("run!(year2026\n    day01, day02\n);\n"),
            "{out2}"
        );
    }

    #[test]
    fn parses_pages() {
        let page = "<main><article class=\"day-desc\"><h2>--- Day 7: Some &amp; Thing ---</h2><p>Hi <em>there</em>.</p><pre><code>1 &lt; 2\n<em>3</em>\n</code></pre></article></main>";
        assert_eq!(title(page).unwrap(), "Some & Thing");
        assert_eq!(first_example(page).unwrap(), "1 < 2\n3\n");
        assert!(article_text(page).starts_with("--- Day 7: Some & Thing ---\n\nHi there."));
        assert_eq!(form_encode("a,b 1+"), "a%2Cb+1%2B");
        assert_eq!(
            strip_ansi("\x1b[1mPart 1: 42 (3 µs)\x1b[0m"),
            "Part 1: 42 (3 µs)"
        );
    }

    #[test]
    fn template_compiles_shape() {
        let t = template(1, "Hi", "a\"#b\n");
        assert!(t.contains("r##\"a\"#b\n\"##;"), "{t}");
    }
}
