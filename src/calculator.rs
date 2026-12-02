/// Evaluates arithmetic expressions with operator precedence, parentheses,
/// and Indian business percentage formulas (e.g. "50000 + 18%", "12500 - 5%", "18%").
pub fn evaluate_accounting_expr(expr: &str) -> Result<f64, String> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return Ok(0.0);
    }
    let tokens = tokenize(trimmed)?;
    let mut parser = Parser { tokens: &tokens, pos: 0 };
    let val = parser.parse_expr()?;
    if parser.pos < parser.tokens.len() {
        return Err(format!("Unexpected token at position {}", parser.pos));
    }
    if val.is_nan() || val.is_infinite() {
        return Err("Arithmetic overflow or division by zero".into());
    }
    Ok((val * 10000.0).round() / 10000.0)
}

pub fn format_calc_result(expr: &str) -> String {
    match evaluate_accounting_expr(expr) {
        Ok(v) => {
            let r2 = (v * 100.0).round() / 100.0;
            if (v - r2).abs() < 1e-6 {
                format!("{:.2}", v)
            } else {
                format!("{:.4}", v)
            }
        }
        Err(_) => "—".into(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok {
    Num(f64),
    Pct(f64),
    Plus,
    Minus,
    Mul,
    Div,
    LParen,
    RParen,
}

fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_whitespace() || c == ',' {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            let mut dot_seen = c == '.';
            i += 1;
            while i < bytes.len() {
                let ch = bytes[i] as char;
                if ch.is_ascii_digit() || ch == ',' {
                    i += 1;
                } else if ch == '.' && !dot_seen {
                    dot_seen = true;
                    i += 1;
                } else {
                    break;
                }
            }
            let clean_num: String = s[start..i].chars().filter(|&ch| ch != ',').collect();
            let num: f64 = clean_num
                .parse()
                .map_err(|_| format!("Invalid number '{}'", &s[start..i]))?;
            while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'%' {
                i += 1;
                out.push(Tok::Pct(num));
            } else {
                out.push(Tok::Num(num));
            }
            continue;
        }
        match c {
            '+' => out.push(Tok::Plus),
            '-' => out.push(Tok::Minus),
            '*' | 'x' | 'X' => out.push(Tok::Mul),
            '/' => out.push(Tok::Div),
            '(' => out.push(Tok::LParen),
            ')' => out.push(Tok::RParen),
            _ => return Err(format!("Unexpected character '{}'", c)),
        }
        i += 1;
    }
    Ok(out)
}

struct Parser<'a> {
    tokens: &'a [Tok],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&Tok> {
        let t = self.tokens.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Plus => {
                    self.next();
                    if let Some(Tok::Pct(p)) = self.peek().copied() {
                        self.next();
                        lhs += lhs * (p / 100.0);
                    } else {
                        lhs += self.parse_term()?;
                    }
                }
                Tok::Minus => {
                    self.next();
                    if let Some(Tok::Pct(p)) = self.peek().copied() {
                        self.next();
                        lhs -= lhs * (p / 100.0);
                    } else {
                        lhs -= self.parse_term()?;
                    }
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_factor()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Mul => {
                    self.next();
                    lhs *= self.parse_factor()?;
                }
                Tok::Div => {
                    self.next();
                    let rhs = self.parse_factor()?;
                    if rhs.abs() < 1e-12 {
                        return Err("Division by zero".into());
                    }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_factor(&mut self) -> Result<f64, String> {
        match self.next().cloned() {
            Some(Tok::Num(n)) => Ok(n),
            Some(Tok::Pct(p)) => Ok(p / 100.0),
            Some(Tok::Minus) => Ok(-self.parse_factor()?),
            Some(Tok::Plus) => self.parse_factor(),
            Some(Tok::LParen) => {
                let v = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(v),
                    _ => Err("Missing closing ')'".into()),
                }
            }
            _ => Err("Expected number or '('".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculator_precedence_and_percentages() {
        assert_eq!(evaluate_accounting_expr("50000 + 18%").unwrap(), 59000.0);
        assert_eq!(evaluate_accounting_expr("12500 - 5%").unwrap(), 11875.0);
        assert_eq!(evaluate_accounting_expr("18%").unwrap(), 0.18);
        assert_eq!(evaluate_accounting_expr("(1000 + 500) * 1.18").unwrap(), 1770.0);
        assert_eq!(evaluate_accounting_expr("100 + 20 * 3").unwrap(), 160.0);
        assert_eq!(format_calc_result("50,000 + 18%"), "59000.00");
    }
}
