// The programs of ten_programs.lych in Rust, in the same order and with the same numbers.
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt::Write;
use std::time::Instant;
type Res<T> = Result<T, Box<dyn Error>>;

struct Rng { x: i64 }
impl Rng {
    fn next(&mut self, n: i64) -> i64 {
        self.x = (self.x * 1103515245 + 12345) & 2147483647;
        (self.x >> 8) % n
    }
}

fn make_text(n: i64) -> String {
    let mut r = Rng { x: 1 };
    let mut out = vec![];
    for _ in 0..n {
        let a = r.next(100);
        let mut w = format!("Word{}", r.next(a * a + 1));
        if r.next(5) == 0 { w += ","; }
        out.push(w);
    }
    out.join(" ")
}
fn word_freq(text: &str) -> i64 {
    let mut counts: HashMap<String, i64> = HashMap::new();
    for w in text.split(' ') {
        let mut word = w.to_lowercase();
        if word.ends_with(',') { word.pop(); }
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut names: Vec<&String> = counts.keys().collect();
    names.sort_by(|a, b| counts[*b].cmp(&counts[*a]).then(a.cmp(b)));
    let mut t = 0;
    for (i, name) in names[..10].iter().enumerate() { t += counts[*name] * (i as i64 + 1) + name.len() as i64; }
    t + names.len() as i64
}

#[derive(Serialize, Deserialize)]
struct Customer { id: i64, name: String, city: String }
fn make_json(n: i64) -> String {
    let cs: Vec<Customer> = (0..n).map(|i| Customer { id: i, name: format!("Customer {}", i), city: format!("City {}", i % 37) }).collect();
    serde_json::to_string(&cs).unwrap()
}
fn make_csv(n: i64, customers: i64) -> String {
    let mut r = Rng { x: 2 };
    let mut out = vec!["order,customer,amount".to_string()];
    for i in 0..n {
        let (a, b, c) = (r.next(customers), r.next(1000), r.next(90) + 10);
        out.push(format!("{},{},{}.{}", i, a, b, c));
    }
    out.join("\n")
}
fn csv_json(csv: &str, js: &str) -> Res<i64> {
    let mut by_id = HashMap::new();
    for c in serde_json::from_str::<Vec<Customer>>(js)? { by_id.insert(c.id, c); }
    let mut totals: HashMap<String, f64> = HashMap::new();
    for (i, line) in csv.split('\n').enumerate() {
        if i == 0 { continue; }
        let f: Vec<&str> = line.split(',').collect();
        let Some(c) = by_id.get(&f[1].parse::<i64>()?) else { continue };
        *totals.entry(c.city.clone()).or_insert(0.0) += f[2].parse::<f64>()?;
    }
    let mut t = 0;
    for (city, sum) in &totals { t += (sum * 100.0).round() as i64 % 1000 + city.len() as i64; }
    Ok(t)
}

fn make_log(n: i64) -> String {
    let mut r = Rng { x: 3 };
    let mut out = vec![];
    for i in 0..n {
        let h = i * 24 / n;
        let level = ["INFO", "WARN", "ERROR"][r.next(3) as usize];
        let (a, b, c, d) = (r.next(60), r.next(60), r.next(1000), r.next(900));
        out.push(format!("2026-01-05T{:02}:{:02}:{:02} {} GET /api/items/{} {}ms", h, a, b, level, c, d));
    }
    out.join("\n")
}
#[derive(Default)]
struct Hour { count: i64, errors: i64, ms: i64 }
fn log_hours(log: &str) -> Res<i64> {
    let mut hours: HashMap<String, Hour> = HashMap::new();
    for line in log.split('\n') {
        let parts: Vec<&str> = line.split(' ').collect();
        if parts.len() < 5 { continue; }
        let h = hours.entry(parts[0][..13].to_string()).or_default();
        h.count += 1;
        if parts[1] == "ERROR" { h.errors += 1; }
        h.ms += parts[4].replace("ms", "").parse::<i64>()?;
    }
    let mut t = 0;
    for (hour, h) in &hours { t += h.count + h.errors * 3 + h.ms / h.count + hour.len() as i64; }
    Ok(t)
}

fn make_files(dir: &str, n: i64) -> Res<()> {
    let mut r = Rng { x: 4 };
    for i in 0..n {
        let mut out = vec![];
        for _ in 0..800 { out.push(["the", "old_name", "value", "=", "call(old_name)", "x"][r.next(6) as usize]); }
        std::fs::write(format!("{}/f{}.txt", dir, i), out.join(" "))?;
    }
    Ok(())
}
fn replace_files(dir: &str) -> Res<i64> {
    let mut changed = 0;
    for e in std::fs::read_dir(dir)? {
        let name = e?.file_name().into_string().unwrap();
        if !name.ends_with(".txt") { continue; }
        let text = std::fs::read_to_string(format!("{}/{}", dir, name))?;
        let new = text.replace("old_name", "a_new_name");
        if new != text {
            std::fs::write(format!("{}/{}.out", dir, name), &new)?;
            changed += new.len() as i64;
        }
    }
    Ok(changed)
}

#[allow(dead_code)]
struct Node { name: String, size: i64, children: Vec<Node> }
fn make_tree(r: &mut Rng, depth: i64) -> Node {
    let name = format!("node{}", r.next(1000));
    let mut n = Node { name, size: r.next(100), children: vec![] };
    if depth > 0 { for _ in 0..4 { n.children.push(make_tree(r, depth - 1)); } }
    n
}
fn total(n: &Node) -> i64 {
    let mut t = n.size;
    for c in &n.children { t += total(c); }
    t
}
fn change(n: &mut Node, by: i64) {
    if n.size % 2 == 0 { n.size += by } else { n.size -= 1 }
    n.children.retain(|c| c.size != 13);
    for c in &mut n.children { change(c, by); }
}
fn tree(depth: i64) -> i64 {
    let mut root = make_tree(&mut Rng { x: 5 }, depth);
    let mut t = 0;
    for i in 0..5 { change(&mut root, i); t += total(&root); }
    t
}

struct Date { year: i64, month: i64, day: i64 }
fn make_dates(n: i64) -> Vec<String> {
    let mut r = Rng { x: 6 };
    (0..n).map(|_| { let (a, b, c) = (2000 + r.next(30), r.next(12) + 1, r.next(28) + 1); format!("{}-{:02}-{:02}", a, b, c) }).collect()
}
fn parse_date(s: &str) -> Res<Date> {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3 { return Err(format!("bad date: {}", s).into()); }
    Ok(Date { year: p[0].parse()?, month: p[1].parse()?, day: p[2].parse()? })
}
fn weekday(d: &Date) -> i64 {
    let (mut y, mut m) = (d.year, d.month);
    if m < 3 { m += 12; y -= 1; }
    (d.day + (13 * (m + 1)) / 5 + y + y / 4 - y / 100 + y / 400) % 7
}
fn dates(xs: &[String]) -> Res<i64> {
    let mut groups: HashMap<String, Vec<Date>> = HashMap::new();
    for s in xs {
        let d = parse_date(s)?;
        groups.entry(format!("{}-{}", d.year, d.month)).or_default().push(d);
    }
    let mut t = 0;
    for (key, ds) in &groups { t += ds.iter().filter(|d| weekday(d) < 2).count() as i64 * key.len() as i64; }
    Ok(t)
}

fn make_matrix(n: i64, seed: i64) -> Vec<Vec<f64>> {
    let mut r = Rng { x: seed };
    (0..n).map(|_| (0..n).map(|_| r.next(100) as f64 / 10.0).collect()).collect()
}
fn multiply(a: &Vec<Vec<f64>>, b: &Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let n = a.len();
    let m = b[0].len();
    let mut out = vec![];
    for i in 0..n {
        let mut row = vec![0.0; m];
        for j in 0..m {
            let mut s = 0.0;
            for k in 0..b.len() { s += a[i][k] * b[k][j]; }
            row[j] = s;
        }
        out.push(row);
    }
    out
}
fn matrix(a: &Vec<Vec<f64>>, b: &Vec<Vec<f64>>) -> i64 {
    let c = multiply(a, b);
    let mut t = 0.0;
    for i in 0..c.len() { t += c[i][i]; }
    t.round() as i64
}

#[derive(Clone)]
struct Person { first: String, last: String, year: i64, note: String }
#[derive(PartialEq, Eq, Hash)]
struct Key { first: String, last: String, year: i64 }
fn make_people(n: i64) -> Vec<Person> {
    let mut r = Rng { x: 8 };
    (0..n).map(|i| { let (a, b, c) = (r.next(60), r.next(60), r.next(20)); Person { first: format!("First{}", a), last: format!("Last{}", b), year: 1950 + c, note: format!("note {}", i) } }).collect()
}
fn dedupe(ps: &[Person]) -> i64 {
    let mut seen = HashSet::new();
    let mut out = vec![];
    for p in ps {
        let key = Key { first: p.first.clone(), last: p.last.clone(), year: p.year };
        if seen.contains(&key) { continue; }
        seen.insert(key);
        out.push(p.clone());
    }
    out.len() as i64 * 7 + out[out.len() - 1].note.len() as i64
}

enum Token { Num(f64), Name(String), Word(String), Text(String), Op(String) }
fn make_source(n: i64) -> String {
    (0..n).map(|i| format!("let value{} = (x{} + 3.25) * {} // a comment\nif value{} >= 10 {{ print(\"big {}\") }}", i, i % 9, i, i, i)).collect::<Vec<_>>().join("\n")
}
fn tokenize(src: &str) -> Res<Vec<Token>> {
    let words = ["let", "if", "else", "while", "fn", "return"];
    let s = src.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'/' && i + 1 < s.len() && s[i + 1] == b'/' {
            while i < s.len() && s[i] != b'\n' { i += 1; }
        } else if c.is_ascii_digit() {
            let start = i;
            while i < s.len() && (s[i].is_ascii_digit() || s[i] == b'.') { i += 1; }
            out.push(Token::Num(src[start..i].parse()?));
        } else if c.is_ascii_alphabetic() {
            let start = i;
            while i < s.len() && s[i].is_ascii_alphanumeric() { i += 1; }
            let w = &src[start..i];
            if words.contains(&w) { out.push(Token::Word(w.to_string())) } else { out.push(Token::Name(w.to_string())) }
        } else if c == b'"' {
            let end = i + 1 + src[i + 1..].find('"').ok_or("text without an end")?;
            out.push(Token::Text(src[i + 1..end].to_string()));
            i = end + 1;
        } else {
            let mut n = 1;
            if i + 1 < s.len() && [">=", "<=", "==", "!="].contains(&&src[i..i + 2]) { n = 2; }
            out.push(Token::Op(src[i..i + n].to_string()));
            i += n;
        }
    }
    Ok(out)
}
fn tokens(src: &str) -> Res<i64> {
    let mut t = 0;
    for tok in tokenize(src)? {
        t += match tok {
            Token::Num(x) => x as i64,
            Token::Name(s) => s.len() as i64,
            Token::Word(s) => s.len() as i64 * 2,
            Token::Text(s) => s.len() as i64 * 3,
            Token::Op(s) => s.len() as i64 * 5,
        };
    }
    Ok(t)
}

struct Line { name: String, count: i64, price: f64 }
fn make_lines(n: i64) -> Vec<Line> {
    let mut r = Rng { x: 10 };
    (0..n).map(|i| { let c = r.next(100); Line { name: format!("Product {}", i), count: c, price: r.next(10000) as f64 / 100.0 } }).collect()
}
fn report(ls: &[Line]) -> i64 {
    let mut out = String::from("Report\n");
    let mut total = 0.0;
    for (i, l) in ls.iter().enumerate() {
        let sum = l.count as f64 * l.price;
        total += sum;
        writeln!(out, "{:>5} {:<16} {:>4} x {:>8.2} = {:>10.2}", i + 1, l.name, l.count, l.price, sum).unwrap();
    }
    writeln!(out, "Total: {:.2}", total).unwrap();
    let mut t = out.len() as i64;
    for c in out.bytes() { t += c as i64; }
    t
}

fn shown(name: &str, reps: i64, mut f: impl FnMut() -> i64) {
    let mut best = f64::MAX;
    let mut r = 0;
    for _ in 0..7 {
        let t = Instant::now();
        for _ in 0..reps { r = std::hint::black_box(f()); }
        best = best.min(t.elapsed().as_secs_f64() * 1000.0);
    }
    println!("{} {:.2} {}", name, best / reps as f64, r);
}

fn main() -> Res<()> {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let want = |n: &str| only.is_empty() || only.iter().any(|o| o == n);
    use std::hint::black_box as bb;
    if want("word_freq") { let t = make_text(200000); shown("word_freq", 10, || word_freq(bb(&t))); }
    if want("csv_json") { let js = make_json(5000); let csv = make_csv(50000, 5500); shown("csv_json", 10, || csv_json(bb(&csv), bb(&js)).unwrap()); }
    if want("log_hours") { let l = make_log(50000); shown("log_hours", 10, || log_hours(bb(&l)).unwrap()); }
    if want("replace_files") {
        let dir = std::env::temp_dir().join(format!("ten-rs-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let d = dir.to_str().unwrap();
        make_files(d, 100)?;
        shown("replace_files", 1, || replace_files(d).unwrap());
        std::fs::remove_dir_all(&dir)?;
    }
    if want("tree") { shown("tree", 10, || tree(bb(7))); }
    if want("dates") { let ds = make_dates(100000); shown("dates", 5, || dates(bb(&ds)).unwrap()); }
    if want("matrix") { let a = make_matrix(200, 7); let b = make_matrix(200, 77); shown("matrix", 10, || matrix(bb(&a), bb(&b))); }
    if want("dedupe") { let ps = make_people(100000); shown("dedupe", 10, || dedupe(bb(&ps))); }
    if want("tokens") { let s = make_source(10000); shown("tokens", 10, || tokens(bb(&s)).unwrap()); }
    if want("report") { let ls = make_lines(20000); shown("report", 10, || report(bb(&ls))); }
    Ok(())
}
