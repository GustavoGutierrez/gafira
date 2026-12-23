//! The parts of an equation (spec 166): where each letter, number, sign and
//! group is in its source, so one can be changed and the layout stays; and
//! plain writing («x^2/3», «sqrt(2)», «alfa») as LaTeX.

use std::ops::Range;

/// The deepest an equation nests.
const MAX_DEPTH: usize = 40;

/// A piece of the source a person can point at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// Its bytes in the source. For a group in braces, those inside them.
    pub range: Range<usize>,
    /// A letter, number, sign or text; not a group.
    pub leaf: bool,
    /// The group it is in.
    pub parent: Option<usize>,
    /// It stands for an argument without braces: `2` in `x^2`.
    bare: bool,
}

impl Part {
    /// The stretch `range` of a source as a part.
    #[must_use]
    pub fn over(range: Range<usize>) -> Self {
        Self {
            range,
            leaf: false,
            parent: None,
            bare: false,
        }
    }
}

/// How many arguments a command takes; `None` when it stands on its own.
fn arguments(name: &str) -> Option<usize> {
    Some(match name {
        "frac" | "dfrac" | "tfrac" | "cfrac" | "binom" | "dbinom" | "tbinom" | "overset"
        | "underset" | "stackrel" => 2,
        "sqrt" | "overline" | "underline" | "vec" | "hat" | "widehat" | "bar" | "dot" | "ddot"
        | "tilde" | "widetilde" | "overrightarrow" | "overleftarrow" | "overbrace"
        | "underbrace" | "xrightarrow" | "xleftarrow" | "boxed" | "cancel" | "phantom"
        | "boldsymbol" | "mathop" | "mathrel" | "mathbin" | "substack" => 1,
        _ => return None,
    })
}

/// Commands whose argument is one piece of writing.
fn is_word(name: &str) -> bool {
    matches!(
        name,
        "text"
            | "textbf"
            | "textit"
            | "mathrm"
            | "mathbf"
            | "mathsf"
            | "mathtt"
            | "mathit"
            | "mathbb"
            | "mathcal"
            | "mathfrak"
            | "mathscr"
            | "operatorname"
            | "ce"
    )
}

/// Commands that only place or size what is around them.
fn is_layout(name: &str) -> bool {
    matches!(
        name,
        "quad"
            | "qquad"
            | "displaystyle"
            | "textstyle"
            | "scriptstyle"
            | "limits"
            | "nolimits"
            | "hline"
            | "enspace"
            | "thinspace"
    )
}

fn takes_delimiter(name: &str) -> bool {
    matches!(
        name,
        "left"
            | "right"
            | "middle"
            | "big"
            | "Big"
            | "bigg"
            | "Bigg"
            | "bigl"
            | "bigr"
            | "Bigl"
            | "Bigr"
            | "biggl"
            | "biggr"
    )
}

struct Reader<'a> {
    source: &'a str,
    at: usize,
    parts: Vec<Part>,
}

/// The parts of `source`, each group before what it holds; `None` when its
/// braces do not match or it nests too deep.
#[must_use]
pub fn parts(source: &str) -> Option<Vec<Part>> {
    let mut reader = Reader {
        source,
        at: 0,
        parts: vec![Part {
            range: 0..source.len(),
            leaf: false,
            parent: None,
            bare: false,
        }],
    };
    reader.sequence(None, 0, 0)?;
    (reader.at == source.len()).then_some(reader.parts)
}

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        self.source[self.at..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }

    fn spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn push(&mut self, range: Range<usize>, leaf: bool, parent: usize, bare: bool) -> usize {
        self.parts.push(Part {
            range,
            leaf,
            parent: Some(parent),
            bare,
        });
        self.parts.len() - 1
    }

    /// Pieces up to `end`, which is taken, or to the end of the source.
    fn sequence(&mut self, end: Option<char>, parent: usize, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }
        loop {
            self.spaces();
            match (self.peek(), end) {
                (None, None) => return Some(()),
                (None, Some(_)) => return None,
                (Some(c), Some(end)) if c == end => {
                    self.bump();
                    return Some(());
                }
                (Some('}'), _) => return None,
                _ => self.item(parent, false, depth)?,
            }
        }
    }

    /// `{…}`, as a group of its own.
    fn braces(&mut self, parent: usize, depth: usize) -> Option<()> {
        self.bump();
        let group = self.push(self.at..self.at, false, parent, false);
        self.sequence(Some('}'), group, depth + 1)?;
        self.parts[group].range.end = self.at - 1;
        Some(())
    }

    /// The bytes of `{…}`, whatever they say.
    fn skip_braces(&mut self) -> Option<()> {
        self.spaces();
        if self.peek()? != '{' {
            self.bump();
            return Some(());
        }
        let mut open = 0usize;
        loop {
            match self.bump()? {
                '\\' => {
                    self.bump();
                }
                '{' => open += 1,
                '}' => {
                    open -= 1;
                    if open == 0 {
                        return Some(());
                    }
                }
                _ => {}
            }
        }
    }

    /// The name of the command here, after its backslash.
    fn name(&mut self) -> Option<&str> {
        self.bump();
        let from = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.bump();
        }
        if self.at == from {
            self.bump()?;
        }
        Some(&self.source[from..self.at])
    }

    fn item(&mut self, parent: usize, argument: bool, depth: usize) -> Option<()> {
        self.spaces();
        let from = self.at;
        match self.peek()? {
            '{' => return self.braces(parent, depth),
            '}' => return None,
            '^' | '_' => {
                self.bump();
                return self.item(parent, true, depth + 1);
            }
            '&' | '~' | '\'' => {
                self.bump();
                return Some(());
            }
            '\\' => return self.command(from, parent, argument, depth),
            c if c.is_ascii_digit() && !argument => {
                // «3.14» and «3,14» are one number.
                self.bump();
                loop {
                    let mut rest = self.source[self.at..].chars();
                    match (rest.next(), rest.next()) {
                        (Some(c), _) if c.is_ascii_digit() => {}
                        (Some('.' | ','), Some(c)) if c.is_ascii_digit() => {}
                        _ => break,
                    }
                    self.bump();
                }
            }
            _ => {
                self.bump();
            }
        }
        self.push(from..self.at, true, parent, argument);
        Some(())
    }

    fn command(&mut self, from: usize, parent: usize, argument: bool, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }
        let name = self.name()?.to_owned();
        match name.as_str() {
            "\\" => {
                // A new row, with its room: `\\[4pt]`.
                if self.peek() == Some('[') {
                    while self.bump()? != ']' {}
                }
                return Some(());
            }
            "," | ";" | ":" | "!" | " " | ">" => return Some(()),
            "begin" => {
                let at = self.at;
                self.skip_braces()?;
                if self.source[at..self.at].contains("array") {
                    self.skip_braces()?;
                }
                return Some(());
            }
            "end" => return self.skip_braces(),
            name if is_layout(name) => return Some(()),
            name if takes_delimiter(name) => {
                self.spaces();
                if self.peek()? == '\\' {
                    self.name()?;
                } else {
                    self.bump();
                }
                return Some(());
            }
            name if is_word(name) => self.skip_braces()?,
            name => {
                if let Some(count) = arguments(name) {
                    let group = self.push(from..from, false, parent, argument);
                    self.spaces();
                    if self.peek() == Some('[') {
                        self.bump();
                        self.sequence(Some(']'), group, depth + 1)?;
                    }
                    for _ in 0..count {
                        self.item(group, true, depth + 1)?;
                    }
                    self.parts[group].range.end = self.at;
                    return Some(());
                }
            }
        }
        self.push(from..self.at, true, parent, argument);
        Some(())
    }
}

/// `text` between `before` and `after`, with a space where a command would
/// run into a letter.
fn joined(before: &str, text: &str, after: &str) -> String {
    let command_end = |s: &str| {
        let letters = s.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        letters.len() < s.len() && letters.ends_with('\\') && !letters.ends_with("\\\\")
    };
    let letter = |s: &str| s.starts_with(|c: char| c.is_ascii_alphabetic());
    let mut out = before.to_owned();
    if command_end(before) && letter(text) {
        out.push(' ');
    }
    out.push_str(text);
    if command_end(text) && letter(after) {
        out.push(' ');
    }
    out + after
}

/// `source` with `text` in place of `part`.
#[must_use]
pub fn replaced(source: &str, part: &Part, text: &str) -> String {
    let (before, after) = (&source[..part.range.start], &source[part.range.end..]);
    if part.bare {
        format!("{before}{{{text}}}{after}")
    } else {
        joined(before, text, after)
    }
}

/// `source` with every leaf turned into what `change` says of it: its index
/// among the parts and its words.
pub(crate) fn map_leaves(
    source: &str,
    parts: &[Part],
    change: impl Fn(usize, &str) -> String,
) -> String {
    let mut out = String::with_capacity(source.len() * 4);
    let mut at = 0;
    for (i, part) in parts.iter().enumerate().filter(|(_, p)| p.leaf) {
        out.push_str(&source[at..part.range.start]);
        let words = change(i, &source[part.range.clone()]);
        if part.bare {
            out.push('{');
            out.push_str(&words);
            out.push('}');
        } else {
            out.push_str(&words);
            // Never glued to what follows: `\alpha` and `x`.
            out.push(' ');
        }
        at = part.range.end;
    }
    out + &source[at..]
}

/// Signs and letters with their command.
const SIGNS: &[(char, &str)] = &[
    ('α', "alpha"),
    ('β', "beta"),
    ('γ', "gamma"),
    ('δ', "delta"),
    ('ε', "varepsilon"),
    ('ζ', "zeta"),
    ('η', "eta"),
    ('θ', "theta"),
    ('ι', "iota"),
    ('κ', "kappa"),
    ('λ', "lambda"),
    ('μ', "mu"),
    ('ν', "nu"),
    ('ξ', "xi"),
    ('π', "pi"),
    ('ρ', "rho"),
    ('σ', "sigma"),
    ('τ', "tau"),
    ('υ', "upsilon"),
    ('φ', "varphi"),
    ('χ', "chi"),
    ('ψ', "psi"),
    ('ω', "omega"),
    ('Γ', "Gamma"),
    ('Δ', "Delta"),
    ('Θ', "Theta"),
    ('Λ', "Lambda"),
    ('Ξ', "Xi"),
    ('Π', "Pi"),
    ('Σ', "Sigma"),
    ('Φ', "Phi"),
    ('Ψ', "Psi"),
    ('Ω', "Omega"),
    ('±', "pm"),
    ('∓', "mp"),
    ('×', "times"),
    ('÷', "div"),
    ('·', "cdot"),
    ('≤', "leq"),
    ('≥', "geq"),
    ('≠', "neq"),
    ('≈', "approx"),
    ('≡', "equiv"),
    ('∝', "propto"),
    ('∞', "infty"),
    ('∑', "sum"),
    ('∏', "prod"),
    ('∫', "int"),
    ('∬', "iint"),
    ('∮', "oint"),
    ('∂', "partial"),
    ('∇', "nabla"),
    ('→', "to"),
    ('⇒', "Rightarrow"),
    ('⇔', "Leftrightarrow"),
    ('↔', "leftrightarrow"),
    ('∈', "in"),
    ('∉', "notin"),
    ('⊂', "subset"),
    ('⊆', "subseteq"),
    ('∪', "cup"),
    ('∩', "cap"),
    ('∅', "varnothing"),
    ('∀', "forall"),
    ('∃', "exists"),
    ('¬', "neg"),
    ('∧', "land"),
    ('∨', "lor"),
    ('°', "degree"),
    ('∠', "angle"),
    ('⊥', "perp"),
    ('∥', "parallel"),
    ('△', "triangle"),
    ('ℏ', "hbar"),
    ('…', "ldots"),
    ('⋯', "cdots"),
    ('□', "square"),
    ('√', "surd"),
    ('′', "prime"),
    ('≅', "cong"),
    ('∼', "sim"),
];

/// Words written for a sign or a function, in Spanish and English.
const WORDS: &[(&str, &str)] = &[
    ("alfa", "alpha"),
    ("alpha", "alpha"),
    ("beta", "beta"),
    ("gamma", "gamma"),
    ("delta", "delta"),
    ("epsilon", "varepsilon"),
    ("theta", "theta"),
    ("lambda", "lambda"),
    ("mu", "mu"),
    ("pi", "pi"),
    ("rho", "rho"),
    ("sigma", "sigma"),
    ("tau", "tau"),
    ("phi", "varphi"),
    ("psi", "psi"),
    ("omega", "omega"),
    ("Delta", "Delta"),
    ("Sigma", "Sigma"),
    ("Omega", "Omega"),
    ("inf", "infty"),
    ("infinito", "infty"),
    ("infinity", "infty"),
    ("sin", "sin"),
    ("sen", "operatorname{sen}"),
    ("cos", "cos"),
    ("tan", "tan"),
    ("log", "log"),
    ("ln", "ln"),
    ("lim", "lim"),
    ("exp", "exp"),
    ("max", "max"),
    ("min", "min"),
    ("det", "det"),
];

/// How a leaf reads in the field where it is changed: `\alpha` is «α»,
/// `\text{si}` is «si»; any other is as it is.
#[must_use]
pub fn plain(leaf: &str) -> String {
    if let Some(name) = leaf.strip_prefix('\\') {
        if let Some((sign, _)) = SIGNS.iter().find(|(_, n)| *n == name) {
            return sign.to_string();
        }
        if let Some((word, inner)) = name.split_once('{')
            && matches!(word.trim(), "text" | "ce")
        {
            return inner.strip_suffix('}').unwrap_or(inner).to_owned();
        }
        if matches!(name, "%" | "$" | "#" | "&" | "_" | "{" | "}")
            || WORDS.iter().any(|(word, n)| *word == name && *n == name)
        {
            return name.to_owned();
        }
    }
    leaf.to_owned()
}

/// What a person writes in place of `old` as LaTeX. Source with a backslash
/// is taken as it is; a text and a chemical formula stay so.
#[must_use]
pub fn latex(typed: &str, old: &str) -> String {
    let typed = typed.trim_matches('\n');
    for word in ["\\text{", "\\ce{"] {
        if old.starts_with(word) && !typed.contains(['\\', '{', '}']) {
            return format!("{word}{typed}}}");
        }
    }
    if typed.contains('\\') || typed.contains('{') {
        return typed.trim().to_owned();
    }
    let chars: Vec<char> = typed.trim().chars().collect();
    Writer { chars, at: 0 }.expression(0)
}

/// Reads plain writing.
struct Writer {
    chars: Vec<char>,
    at: usize,
}

impl Writer {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn run(&mut self, keep: impl Fn(char) -> bool) -> String {
        let from = self.at;
        while self.peek().is_some_and(&keep) {
            self.at += 1;
        }
        self.chars[from..self.at].iter().collect()
    }

    /// Terms up to the closing parenthesis of `depth`, or the end.
    fn expression(&mut self, depth: usize) -> String {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if c == ')' && depth > 0 {
                break;
            }
            let mut term = self.product(depth);
            while self.peek() == Some('/') && !term.is_empty() {
                self.at += 1;
                let under = self.product(depth);
                term = format!("\\frac{{{}}}{{{}}}", bare(&term), bare(&under));
            }
            out = joined(&out, &term, "");
        }
        out
    }

    /// Pieces written together, «2x» or «f(x)»: a fraction takes them whole.
    fn product(&mut self, depth: usize) -> String {
        let factor = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '(');
        let mut out = String::new();
        loop {
            let first = self.peek();
            out = joined(&out, &self.term(depth), "");
            if !factor(first) || !factor(self.peek()) {
                return out;
            }
        }
    }

    /// One piece with its powers and indices.
    fn term(&mut self, depth: usize) -> String {
        let mut out = self.atom(depth);
        while let Some(mark @ ('^' | '_')) = self.peek() {
            self.at += 1;
            let sign = if matches!(self.peek(), Some('-' | '+')) {
                self.at += 1;
                self.chars[self.at - 1].to_string()
            } else {
                String::new()
            };
            let up = self.atom(depth);
            out = format!("{out}{mark}{{{sign}{}}}", bare(&up));
        }
        out
    }

    fn atom(&mut self, depth: usize) -> String {
        let Some(c) = self.peek() else {
            return String::new();
        };
        if c.is_ascii_digit() {
            return self.run(|c| c.is_ascii_digit() || matches!(c, '.' | ','));
        }
        if c.is_alphabetic() && !SIGNS.iter().any(|(s, _)| *s == c) {
            let word = self.run(|c| c.is_alphabetic() && !SIGNS.iter().any(|(s, _)| *s == c));
            if matches!(word.as_str(), "sqrt" | "raiz" | "raíz") && self.peek() == Some('(') {
                let inside = self.atom(depth);
                return format!("\\sqrt{{{}}}", bare(&inside));
            }
            if let Some((_, name)) = WORDS.iter().find(|(w, _)| *w == word) {
                return format!("\\{name}");
            }
            // «xy» is x by y; «masa» is a word.
            return if word.chars().count() > 2 || !word.is_ascii() {
                format!("\\text{{{word}}}")
            } else {
                word
            };
        }
        self.at += 1;
        if c == '(' && depth < MAX_DEPTH {
            let inside = self.expression(depth + 1);
            if self.peek() == Some(')') {
                self.at += 1;
                return format!("\\left({inside}\\right)");
            }
            return format!("({inside}");
        }
        if let Some((_, name)) = SIGNS.iter().find(|(s, _)| *s == c) {
            return format!("\\{name}");
        }
        match c {
            '*' => "\\cdot".to_owned(),
            '%' | '$' | '#' | '&' | '_' => format!("\\{c}"),
            '^' | '/' => String::new(),
            _ => c.to_string(),
        }
    }
}

/// `term` without the parentheses that only held it together.
fn bare(term: &str) -> &str {
    term.strip_prefix("\\left(")
        .and_then(|t| t.strip_suffix("\\right)"))
        .filter(|t| !t.contains("\\right)"))
        .unwrap_or(term)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaves(source: &str) -> Vec<&str> {
        parts(source)
            .expect("parts")
            .into_iter()
            .filter(|p| p.leaf)
            .map(|p| &source[p.range])
            .collect()
    }

    // S166-03: every letter, number and sign is a part; what places them is not.
    #[test]
    fn s166_03_the_parts_of_an_equation() {
        assert_eq!(
            leaves(r"x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}"),
            [
                "x", "=", "-", "b", r"\pm", "b", "2", "-", "4", "a", "c", "2", "a"
            ]
        );
        assert_eq!(
            leaves(r"\sum_{i=1}^{n} x_i"),
            [r"\sum", "i", "=", "1", "n", "x", "i"]
        );
        assert_eq!(
            leaves(r"\begin{array}{cc}a&12.5\\[4pt]\text{si }&\ce{H2O}\end{array}"),
            ["a", "12.5", r"\text{si }", r"\ce{H2O}"]
        );
        assert_eq!(
            leaves(r"\left(\frac12\right)\,\sqrt[3]{x}"),
            ["1", "2", "3", "x"]
        );
        for wrong in ["{a", "a}", r"\frac{a}", r"\sqrt[3", r"\text{a"] {
            assert_eq!(parts(wrong), None, "{wrong}");
        }
        assert_eq!(parts(&"{".repeat(5000)), None);
    }

    // S166-03: a part knows the group it is in, up to the whole.
    #[test]
    fn s166_03_a_part_is_in_a_group() {
        let source = r"y=\sqrt{b+c}";
        let all = parts(source).expect("parts");
        let c = all.iter().rposition(|p| p.leaf).expect("c");
        let mut chain = vec![];
        let mut at = Some(c);
        while let Some(i) = at {
            chain.push(&source[all[i].range.clone()]);
            at = all[i].parent;
        }
        assert_eq!(chain, ["c", "b+c", r"\sqrt{b+c}", source]);
    }

    // S166-04: another value in a part leaves the rest as it was.
    #[test]
    fn s166_04_a_part_is_replaced_in_place() {
        let put = |source: &str, n: usize, text: &str| {
            let all = parts(source).expect("parts");
            let part = all.iter().filter(|p| p.leaf).nth(n).expect("leaf");
            replaced(source, part, text)
        };
        assert_eq!(put("x^2", 1, "10"), "x^{10}");
        assert_eq!(put(r"\frac{a}{b}", 0, "a+1"), r"\frac{a+1}{b}");
        assert_eq!(put("ab", 0, r"\alpha"), r"\alpha b");
        assert_eq!(put(r"\alpha 2", 1, "x"), r"\alpha x");
    }

    // S166-04: plain writing becomes mathematics.
    #[test]
    fn s166_04_plain_writing_is_latex() {
        for (typed, wanted) in [
            ("x^10", "x^{10}"),
            ("1/2", r"\frac{1}{2}"),
            ("(a+b)/2", r"\frac{a+b}{2}"),
            ("sqrt(x+1)", r"\sqrt{x+1}"),
            ("2pi", r"2\pi"),
            ("α≤β", r"\alpha\leq\beta"),
            ("masa", r"\text{masa}"),
            ("mc^2", "mc^{2}"),
            ("50%", r"50\%"),
            ("e^-x", "e^{-x}"),
            ("sin(x)", r"\sin\left(x\right)"),
            (r"\frac{a}{b}", r"\frac{a}{b}"),
        ] {
            assert_eq!(latex(typed, "x"), wanted, "{typed}");
            assert!(parts(&latex(typed, "x")).is_some(), "{typed}");
        }
        // Pieces written together go whole in a fraction.
        assert_eq!(latex("2x/3", "x"), r"\frac{2x}{3}");
        assert_eq!(latex("a+f(x)/2y", "x"), r"a+\frac{f\left(x\right)}{2y}");
        assert_eq!(latex("(a+b)/(c+d)", "x"), r"\frac{a+b}{c+d}");
        assert_eq!(latex("si x > 0", r"\text{x}"), r"\text{si x > 0}");
        assert_eq!(latex("CO2 + H2O", r"\ce{H2}"), r"\ce{CO2 + H2O}");
        assert_eq!(plain(r"\pm"), "±");
        assert_eq!(plain(r"\text{si }"), "si ");
        for (sign, name) in SIGNS {
            assert_eq!(
                latex(&plain(&format!("\\{name}")), "x"),
                format!("\\{name}"),
                "{sign}"
            );
        }
    }
}
