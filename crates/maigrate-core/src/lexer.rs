//! Tokenizer für T-SQL. Trennt Skripte an `GO` in Batches.
//!
//! Kommentare fallen weg. Bezeichner in `[...]` und `"..."` werden zu [`TokKind::Ident`].

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokKind {
    /// Wort ohne Anführungszeichen: Schlüsselwort, Name, `@var`, `#tmp`.
    Word,
    /// Bezeichner in `[...]` oder `"..."`; `text` ohne Klammern.
    Ident,
    /// String-Literal; `text` ohne Anführungszeichen, `''` aufgelöst.
    Str,
    /// Zahl, auch `0x…`.
    Num,
    /// Einzelnes Zeichen: `( ) , . ;` usw.
    Sym,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokKind,
    pub text: String,
    /// Zeile in der Datei, ab 1.
    pub line: u32,
}

impl Token {
    /// Ist das Token das Schlüsselwort `kw` (ohne Unterschied von Gross/Klein)?
    pub fn is_kw(&self, kw: &str) -> bool {
        self.kind == TokKind::Word && self.text.eq_ignore_ascii_case(kw)
    }
    pub fn is_sym(&self, c: char) -> bool {
        self.kind == TokKind::Sym && self.text.len() == 1 && self.text.starts_with(c)
    }
    /// Name: Wort oder Bezeichner in Klammern.
    pub fn is_name(&self) -> bool {
        matches!(self.kind, TokKind::Word | TokKind::Ident)
    }
}

/// Ein Batch: Tokens zwischen zwei `GO`.
#[derive(Debug, Clone)]
pub struct Batch {
    pub tokens: Vec<Token>,
}

/// Zerlegt ein Skript in Batches.
pub fn lex(text: &str) -> Vec<Batch> {
    let chars: Vec<char> = text.chars().collect();
    let mut batches = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    let mut i = 0;
    let mut line: u32 = 1;
    // Zeile des letzten Tokens, um `GO` am Zeilenanfang zu erkennen.
    let mut last_tok_line: u32 = 0;

    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // Kommentar bis Zeilenende
        if c == '-' && chars.get(i + 1) == Some(&'-') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // Blockkommentar, verschachtelt wie in T-SQL
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            let mut depth = 0;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    if chars[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
            continue;
        }
        let start_line = line;
        // String-Literal, auch N'...'
        if c == '\''
            || ((c == 'N' || c == 'n')
                && chars.get(i + 1) == Some(&'\'')
                && !prev_is_word(&chars, i))
        {
            if c != '\'' {
                i += 1;
            }
            i += 1;
            let mut s = String::new();
            while i < chars.len() {
                if chars[i] == '\'' {
                    if chars.get(i + 1) == Some(&'\'') {
                        s.push('\'');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                if chars[i] == '\n' {
                    line += 1;
                }
                s.push(chars[i]);
                i += 1;
            }
            cur.push(tok(TokKind::Str, s, start_line));
            last_tok_line = start_line;
            continue;
        }
        // Bezeichner in Klammern oder Anführungszeichen
        if c == '[' || c == '"' {
            let close = if c == '[' { ']' } else { '"' };
            i += 1;
            let mut s = String::new();
            while i < chars.len() {
                if chars[i] == close {
                    if chars.get(i + 1) == Some(&close) {
                        s.push(close);
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                if chars[i] == '\n' {
                    line += 1;
                }
                s.push(chars[i]);
                i += 1;
            }
            cur.push(tok(TokKind::Ident, s, start_line));
            last_tok_line = start_line;
            continue;
        }
        // Zahl
        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            let mut s = String::new();
            if c == '0' && matches!(chars.get(i + 1), Some('x') | Some('X')) {
                s.push_str("0x");
                i += 2;
                while i < chars.len() && chars[i].is_ascii_hexdigit() {
                    s.push(chars[i]);
                    i += 1;
                }
            } else {
                while i < chars.len() {
                    let d = chars[i];
                    let exp_sign =
                        matches!(d, '+' | '-') && matches!(s.chars().last(), Some('e') | Some('E'));
                    if d.is_ascii_digit() || d == '.' || d == 'e' || d == 'E' || exp_sign {
                        s.push(d);
                        i += 1;
                    } else {
                        break;
                    }
                }
            }
            cur.push(tok(TokKind::Num, s, start_line));
            last_tok_line = start_line;
            continue;
        }
        // Wort
        if is_word_start(c) {
            let mut s = String::new();
            while i < chars.len() && is_word_char(chars[i]) {
                s.push(chars[i]);
                i += 1;
            }
            // `GO` allein auf der Zeile (optional mit Zähler) trennt Batches.
            if s.eq_ignore_ascii_case("GO")
                && last_tok_line != start_line
                && rest_of_line_is_go_tail(&chars, i)
            {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                if !cur.is_empty() {
                    batches.push(Batch {
                        tokens: std::mem::take(&mut cur),
                    });
                }
                continue;
            }
            cur.push(tok(TokKind::Word, s, start_line));
            last_tok_line = start_line;
            continue;
        }
        cur.push(tok(TokKind::Sym, c.to_string(), start_line));
        last_tok_line = start_line;
        i += 1;
    }
    if !cur.is_empty() {
        batches.push(Batch { tokens: cur });
    }
    batches
}

fn tok(kind: TokKind, text: String, line: u32) -> Token {
    Token { kind, text, line }
}

fn is_word_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '@' || c == '#'
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '@' || c == '#' || c == '$'
}

fn prev_is_word(chars: &[char], i: usize) -> bool {
    i > 0 && is_word_char(chars[i - 1])
}

/// Nach `GO` darf auf der Zeile nur noch eine Zahl oder ein Kommentar stehen.
fn rest_of_line_is_go_tail(chars: &[char], mut i: usize) -> bool {
    while i < chars.len() && chars[i] != '\n' {
        let c = chars[i];
        if c == '-' && chars.get(i + 1) == Some(&'-') {
            return true;
        }
        if !(c.is_whitespace() || c.is_ascii_digit()) {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trennt_batches_an_go() {
        let b = lex("USE [x]\nGO\nCREATE TABLE t (a int)\n  go  \n");
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].tokens[1].text, "x");
        assert_eq!(b[1].tokens[0].line, 3);
    }

    #[test]
    fn go_im_namen_trennt_nicht() {
        let b = lex("SELECT a\nFROM go_tab\nGO 5\n");
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].tokens.len(), 4);
    }

    #[test]
    fn kommentare_und_strings() {
        let b = lex("/* a /* b */ c */ SELECT N'it''s' -- weg\n, [a]]b]");
        let t = &b[0].tokens;
        assert_eq!(t[0].text, "SELECT");
        assert_eq!(t[1].kind, TokKind::Str);
        assert_eq!(t[1].text, "it's");
        assert_eq!(t[3].kind, TokKind::Ident);
        assert_eq!(t[3].text, "a]b");
    }
}
