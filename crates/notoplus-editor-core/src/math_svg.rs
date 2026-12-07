use parking_lot::Mutex;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::OnceLock;

const MAX_MATH_CACHE_ENTRIES: usize = 256;

static MATH_SVG_CACHE: OnceLock<Mutex<HashMap<u64, String>>> = OnceLock::new();

fn cache_handle() -> &'static Mutex<HashMap<u64, String>> {
    MATH_SVG_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn fnv1a_hash(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in text.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn escape_svg_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

fn replace_common_latex_symbols(input: &str) -> String {
    let replacements = [
        ("\\alpha", "α"),
        ("\\beta", "β"),
        ("\\gamma", "γ"),
        ("\\delta", "δ"),
        ("\\theta", "θ"),
        ("\\lambda", "λ"),
        ("\\mu", "μ"),
        ("\\pi", "π"),
        ("\\sigma", "σ"),
        ("\\phi", "φ"),
        ("\\omega", "ω"),
        ("\\Omega", "Ω"),
        ("\\Sigma", "Σ"),
        ("\\Delta", "Δ"),
        ("\\sum", "∑"),
        ("\\int", "∫"),
        ("\\prod", "∏"),
        ("\\infty", "∞"),
        ("\\pm", "±"),
        ("\\leq", "≤"),
        ("\\le", "≤"),
        ("\\geq", "≥"),
        ("\\ge", "≥"),
        ("\\neq", "≠"),
        ("\\ne", "≠"),
        ("\\approx", "≈"),
        ("\\times", "×"),
        ("\\cdot", "·"),
        ("\\rightarrow", "→"),
        ("\\leftarrow", "←"),
        ("\\Rightarrow", "⇒"),
        ("\\to", "→"),
        ("\\sqrt", "√"),
    ];
    let mut out = input.to_string();
    for (pat, sym) in replacements {
        out = out.replace(pat, sym);
    }
    out
}

/// Converts common LaTeX commands (`\alpha`, `\sum`, `\frac{a}{b}`, etc.) into readable Unicode typography.
#[must_use]
pub fn format_latex_unicode(input: &str) -> String {
    let trimmed = input.trim();
    if let Some(rest) = trimmed.strip_prefix("\\frac")
        && let Some((num, after_num)) = try_extract_brace_arg(rest.trim_start())
        && let Some((den, suffix)) = try_extract_brace_arg(after_num.trim_start())
    {
        let n = replace_common_latex_symbols(num.trim());
        let d = replace_common_latex_symbols(den.trim());
        let s = replace_common_latex_symbols(suffix.trim());
        return format!("({n}) / ({d}) {s}").trim_end().to_string();
    }
    replace_common_latex_symbols(trimmed)
}

fn try_extract_brace_arg(s: &str) -> Option<(&str, &str)> {
    let inner = s.strip_prefix('{')?;
    let mut depth = 1_usize;
    for (idx, ch) in inner.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&inner[..idx], &inner[idx + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

fn render_frac_svg(num: &str, den: &str, suffix: &str) -> String {
    let num_clean = replace_common_latex_symbols(num.trim());
    let den_clean = replace_common_latex_symbols(den.trim());
    let suf_clean = replace_common_latex_symbols(suffix.trim());
    let frac_chars = num_clean
        .chars()
        .count()
        .max(den_clean.chars().count())
        .max(2);
    let frac_w = 24 + frac_chars * 10;
    let suf_w = if suf_clean.is_empty() {
        0
    } else {
        16 + suf_clean.chars().count() * 9
    };
    let total_w = (frac_w + suf_w + 16).max(80);
    let mid_x = frac_w / 2 + 8;

    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{total_w}\" height=\"54\" viewBox=\"0 0 {total_w} 54\">"
    );
    let _ = write!(
        svg,
        "<text x=\"{mid_x}\" y=\"20\" text-anchor=\"middle\" font-family=\"serif\" font-size=\"15\" fill=\"currentColor\">{}</text>",
        escape_svg_text(&num_clean)
    );
    let x1 = 8;
    let x2 = 8 + frac_w;
    let _ = write!(
        svg,
        "<line x1=\"{x1}\" y1=\"27\" x2=\"{x2}\" y2=\"27\" stroke=\"currentColor\" stroke-width=\"1.4\"/>"
    );
    let _ = write!(
        svg,
        "<text x=\"{mid_x}\" y=\"44\" text-anchor=\"middle\" font-family=\"serif\" font-size=\"15\" fill=\"currentColor\">{}</text>",
        escape_svg_text(&den_clean)
    );
    if !suf_clean.is_empty() {
        let sx = x2 + 8;
        let _ = write!(
            svg,
            "<text x=\"{sx}\" y=\"32\" font-family=\"serif\" font-size=\"16\" fill=\"currentColor\">{}</text>",
            escape_svg_text(&suf_clean)
        );
    }
    svg.push_str("</svg>");
    svg
}

fn build_svg_for_latex(raw_latex: &str) -> String {
    let trimmed = raw_latex.trim();
    if let Some(after_frac) = trimmed.strip_prefix("\\frac")
        && let Some((num, rest)) = try_extract_brace_arg(after_frac.trim_start())
        && let Some((den, tail)) = try_extract_brace_arg(rest.trim_start())
    {
        return render_frac_svg(num, den, tail);
    }

    let readable = replace_common_latex_symbols(trimmed).replace(['{', '}'], "");
    let char_len = readable.chars().count().max(4);
    let width = (char_len * 10 + 28).clamp(80, 960);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"38\" viewBox=\"0 0 {width} 38\">\
         <text x=\"12\" y=\"25\" font-family=\"serif\" font-size=\"16\" fill=\"currentColor\">{}</text>\
         </svg>",
        escape_svg_text(&readable)
    )
}

/// Renders a LaTeX math expression into deterministic, cached pure-Rust SVG markup.
#[must_use]
pub fn render_latex_to_svg(latex: &str) -> String {
    let normalized = latex.trim();
    let key = fnv1a_hash(normalized);
    {
        let guard = cache_handle().lock();
        if let Some(hit) = guard.get(&key) {
            return hit.clone();
        }
    }
    let rendered = build_svg_for_latex(normalized);
    {
        let mut guard = cache_handle().lock();
        if guard.len() >= MAX_MATH_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, rendered.clone());
    }
    rendered
}
