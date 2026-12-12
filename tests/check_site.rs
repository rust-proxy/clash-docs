---cargo
[package]
edition = "2024"

[dependencies]
serde_json = "1"
url = "2"
---

//! Check the bilingual contract in the generated GitHub Pages artifact.
//! Run with `cargo +nightly -Zscript tests/check_site.rs` after building `site/`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;
use url::Url;

const ORIGIN: &str = "https://docs.oxi-proxy.dev";
const HOST: &str = "docs.oxi-proxy.dev";
const LANGS: &[&str] = &["en", "zh"];

struct Element {
	tag: String,
	attrs: HashMap<String, String>,
}

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("{error}");
			ExitCode::FAILURE
		}
	}
}

fn run() -> Result<(), Box<dyn Error>> {
	let root = repo_root();
	let site = root.join("site");
	if !site.is_dir() {
		return Err(format!(
			"generated site not found: {}; run `cargo +nightly -Zscript build_site.rs` first",
			site.display()
		)
		.into());
	}

	let mut html_files = Vec::new();
	collect_files(&site, "html", &mut html_files)?;
	html_files.sort();

	let mut pages: HashMap<PathBuf, Vec<Element>> = HashMap::with_capacity(html_files.len());
	for path in &html_files {
		let text = std::fs::read_to_string(path)?;
		let canonical = path.canonicalize()?;
		pages.insert(canonical, parse_html(&text));
	}

	for path in &html_files {
		let canonical = path.canonicalize()?;
		let elements = pages
			.get(&canonical)
			.ok_or_else(|| format!("missing parsed page for {}", path.display()))?;
		let rel = path.strip_prefix(&site)?;
		let url = Url::parse(&format!("{ORIGIN}/{}", to_posix_path(rel)))?;

		for element in elements {
			let link = element
				.attrs
				.get("href")
				.filter(|value| !value.is_empty())
				.or_else(|| element.attrs.get("src").filter(|value| !value.is_empty()));
			let Some(link) = link else {
				continue;
			};

			let Ok(target) = url.join(link) else {
				continue;
			};
			if target.scheme() != "https" || target.host_str() != Some(HOST) {
				continue;
			}

			let decoded_path = percent_decode(target.path());
			let mut dest = site.join(decoded_path.trim_start_matches('/'));
			if dest.is_dir() {
				dest.push("index.html");
			}
			if !dest.is_file() {
				return Err(format!(
					"broken internal link in {}: {link} (resolved to {})",
					path.display(),
					dest.display()
				)
				.into());
			}
		}
	}

	for &lang in LANGS {
		let lang_root = site.join("clash").join(lang);
		let search_path = lang_root.join("search.json");
		let index: Value = serde_json::from_str(&std::fs::read_to_string(&search_path)?)?;

		let config_lang: Vec<&str> = index
			.get("config")
			.and_then(|config| config.get("lang"))
			.and_then(Value::as_array)
			.ok_or_else(|| format!("missing config.lang in {}", search_path.display()))?
			.iter()
			.filter_map(Value::as_str)
			.collect();
		if config_lang != [lang] {
			return Err(format!(
				"unexpected search index language in {}: expected [{lang}], got {config_lang:?}",
				search_path.display()
			)
			.into());
		}

		let locations: BTreeSet<String> = index
			.get("items")
			.and_then(Value::as_array)
			.ok_or_else(|| format!("missing items array in {}", search_path.display()))?
			.iter()
			.filter_map(|item| item.get("location").and_then(Value::as_str))
			.map(str::to_owned)
			.collect();

		let docs_root = root.join("docs").join(lang);
		let mut sources = Vec::new();
		collect_files(&docs_root, "md", &mut sources)?;
		sources.sort();

		for source in sources {
			let rel = source.strip_prefix(&docs_root)?;
			let stem = rel.with_extension("");
			let route = if stem.file_name().and_then(|name| name.to_str()) == Some("index") {
				stem.parent().unwrap_or_else(|| Path::new("")).to_path_buf()
			} else {
				stem
			};
			let route_posix = to_posix_path(&route);
			let suffix = if route_posix.is_empty() {
				String::new()
			} else {
				format!("{route_posix}/")
			};

			if !locations.contains(&suffix) {
				return Err(format!(
					"route {suffix:?} for lang {lang:?} missing from {}",
					search_path.display()
				)
				.into());
			}

			let html_path = if route.as_os_str().is_empty() {
				lang_root.join("index.html")
			} else {
				lang_root.join(&route).join("index.html")
			};
			let canonical = html_path.canonicalize().map_err(|error| {
				format!(
					"missing generated HTML page {} for lang {lang:?}: {error}",
					html_path.display()
				)
			})?;
			let elements = pages
				.get(&canonical)
				.ok_or_else(|| format!("missing parsed HTML page {}", html_path.display()))?;

			let has_lang = elements.iter().any(|element| {
				element.tag == "html"
					&& element.attrs.get("lang").map(String::as_str) == Some(lang)
			});
			if !has_lang {
				return Err(format!(
					"missing <html lang=\"{lang}\"> in {}",
					html_path.display()
				)
				.into());
			}

			let expected: BTreeMap<String, String> = LANGS
				.iter()
				.map(|code| ((*code).to_owned(), format!("/clash/{code}/{suffix}")))
				.collect();

			for tag in ["a", "link"] {
				let mut alternate = BTreeMap::new();
				for element in elements {
					if element.tag == tag {
						if let Some(hreflang) = element.attrs.get("hreflang") {
							let href = element.attrs.get("href").cloned().unwrap_or_default();
							alternate.insert(hreflang.clone(), href);
						}
					}
				}
				if alternate != expected {
					return Err(format!(
						"alternate <{tag}> hreflang mismatch for ({lang}, {suffix:?}): expected {expected:?}, got {alternate:?}"
					)
					.into());
				}
			}
		}
	}

	println!("Bilingual site checks passed");
	Ok(())
}

fn collect_files(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
	for entry in std::fs::read_dir(dir)? {
		let path = entry?.path();
		if path.is_dir() {
			collect_files(&path, extension, out)?;
		} else if path.extension().and_then(|ext| ext.to_str()) == Some(extension) {
			out.push(path);
		}
	}
	Ok(())
}

fn to_posix_path(path: &Path) -> String {
	path.components()
		.map(|component| component.as_os_str().to_string_lossy().into_owned())
		.collect::<Vec<_>>()
		.join("/")
}

fn repo_root() -> PathBuf {
	if let Ok(dir) = std::env::var("CARGO_MANIFEST_DIR") {
		let root = Path::new(&dir).join("..");
		if let Ok(canonical) = root.canonicalize() {
			return canonical;
		}
	}
	std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn parse_html(text: &str) -> Vec<Element> {
	let bytes = text.as_bytes();
	let mut elements = Vec::new();
	let mut i = 0;
	while i < bytes.len() {
		if bytes[i] != b'<' {
			i += 1;
			continue;
		}
		if text[i..].starts_with("<!--") {
			i = text[i + 4..]
				.find("-->")
				.map(|end| i + 4 + end + 3)
				.unwrap_or(bytes.len());
			continue;
		}
		if i + 1 < bytes.len() && (bytes[i + 1] == b'!' || bytes[i + 1] == b'?') {
			i = text[i..].find('>').map(|end| i + end + 1).unwrap_or(bytes.len());
			continue;
		}
		if i + 1 < bytes.len() && bytes[i + 1] == b'/' {
			i = text[i..].find('>').map(|end| i + end + 1).unwrap_or(bytes.len());
			continue;
		}

		let mut j = i + 1;
		while j < bytes.len()
			&& (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-' || bytes[j] == b':')
		{
			j += 1;
		}
		let tag = text[i + 1..j].to_ascii_lowercase();
		let (attrs, next) = parse_attributes(text, j);
		i = next;

		if !tag.is_empty() {
			elements.push(Element { tag: tag.clone(), attrs });
		}
		if tag == "script" || tag == "style" {
			if let Some(offset) = find_ignore_ascii_case(&text[i..], &format!("</{tag}")) {
				i += offset;
			}
		}
	}
	elements
}

fn parse_attributes(text: &str, mut k: usize) -> (HashMap<String, String>, usize) {
	let bytes = text.as_bytes();
	let mut attributes = HashMap::new();
	loop {
		while k < bytes.len() && (bytes[k] as char).is_whitespace() {
			k += 1;
		}
		if k >= bytes.len() {
			break;
		}
		if bytes[k] == b'>' {
			k += 1;
			break;
		}
		if bytes[k] == b'/' {
			k += 1;
			continue;
		}
		let name_start = k;
		while k < bytes.len()
			&& !(bytes[k] as char).is_whitespace()
			&& bytes[k] != b'='
			&& bytes[k] != b'>'
			&& bytes[k] != b'/'
		{
			k += 1;
		}
		let name = text[name_start..k].to_ascii_lowercase();
		while k < bytes.len() && (bytes[k] as char).is_whitespace() {
			k += 1;
		}
		let mut value = String::new();
		if k < bytes.len() && bytes[k] == b'=' {
			k += 1;
			while k < bytes.len() && (bytes[k] as char).is_whitespace() {
				k += 1;
			}
			if k < bytes.len() && (bytes[k] == b'"' || bytes[k] == b'\'') {
				let quote = bytes[k];
				k += 1;
				let value_start = k;
				while k < bytes.len() && bytes[k] != quote {
					k += 1;
				}
				value = text[value_start..k].to_owned();
				if k < bytes.len() {
					k += 1;
				}
			} else {
				let value_start = k;
				while k < bytes.len() && !(bytes[k] as char).is_whitespace() && bytes[k] != b'>' {
					k += 1;
				}
				value = text[value_start..k].to_owned();
			}
		}
		if !name.is_empty() {
			attributes.insert(name, decode_entities(&value));
		}
	}
	(attributes, k)
}

fn find_ignore_ascii_case(haystack: &str, needle: &str) -> Option<usize> {
	haystack
		.as_bytes()
		.windows(needle.len())
		.position(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

fn decode_entities(value: &str) -> String {
	let mut output = String::with_capacity(value.len());
	let mut rest = value;
	while let Some(index) = rest.find('&') {
		output.push_str(&rest[..index]);
		rest = &rest[index..];
		if let Some(end) = rest.find(';') {
			let entity = &rest[1..end];
			if let Some(decoded) = decode_entity(entity) {
				output.push(decoded);
				rest = &rest[end + 1..];
				continue;
			}
		}
		output.push('&');
		rest = &rest[1..];
	}
	output.push_str(rest);
	output
}

fn decode_entity(entity: &str) -> Option<char> {
	if let Some(digits) = entity.strip_prefix('#') {
		let (radix, digits) = match digits.strip_prefix('x').or_else(|| digits.strip_prefix('X')) {
			Some(hex) => (16, hex),
			None => (10, digits),
		};
		return u32::from_str_radix(digits, radix).ok().and_then(char::from_u32);
	}
	match entity {
		"amp" => Some('&'),
		"lt" => Some('<'),
		"gt" => Some('>'),
		"quot" => Some('"'),
		"apos" => Some('\''),
		_ => None,
	}
}

fn percent_decode(value: &str) -> String {
	let bytes = value.as_bytes();
	let mut output = Vec::with_capacity(bytes.len());
	let mut i = 0;
	while i < bytes.len() {
		if bytes[i] == b'%' && i + 2 < bytes.len() {
			if let Ok(byte) = u8::from_str_radix(&value[i + 1..i + 3], 16) {
				output.push(byte);
				i += 3;
				continue;
			}
		}
		output.push(bytes[i]);
		i += 1;
	}
	String::from_utf8_lossy(&output).into_owned()
}
