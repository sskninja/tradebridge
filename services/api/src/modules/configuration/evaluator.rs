use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Comma,
}

fn tokenize(expr: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        match ch {
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' => {
                tokens.push(Token::Star);
                i += 1;
            }
            '/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            ',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let raw: String = chars[start..i].iter().collect();
                let num = raw
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid numeric literal: {raw}"))?;
                if !num.is_finite() {
                    return Err("Numeric literal out of range".into());
                }
                tokens.push(Token::Number(num));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
                {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                tokens.push(Token::Ident(ident));
            }
            other => return Err(format!("Unsupported character in expression: '{other}'")),
        }
    }

    if tokens.is_empty() {
        return Err("Formula expression cannot be empty".into());
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    allowed_vars: &'a HashSet<String>,
    vars: &'a HashMap<String, f64>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut left = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.next();
                    left += self.parse_term()?;
                }
                Token::Minus => {
                    self.next();
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut left = self.parse_factor()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.next();
                    left *= self.parse_factor()?;
                }
                Token::Slash => {
                    self.next();
                    let denom = self.parse_factor()?;
                    if denom.abs() < 1e-12 {
                        return Err("Division by zero is not permitted".into());
                    }
                    left /= denom;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::Minus) => Ok(-self.parse_factor()?),
            Some(Token::Plus) => self.parse_factor(),
            Some(Token::LParen) => {
                let val = self.parse_expr()?;
                match self.next() {
                    Some(Token::RParen) => Ok(val),
                    _ => Err("Mismatched parentheses in expression".into()),
                }
            }
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next(); // consume '('
                    let arg1 = self.parse_expr()?;
                    let result = match name.as_str() {
                        "round" => {
                            if !matches!(self.next(), Some(Token::RParen)) {
                                return Err("round() expects 1 argument".into());
                            }
                            (arg1 * 100.0).round() / 100.0
                        }
                        "min" => {
                            if !matches!(self.next(), Some(Token::Comma)) {
                                return Err("min() expects 2 arguments".into());
                            }
                            let arg2 = self.parse_expr()?;
                            if !matches!(self.next(), Some(Token::RParen)) {
                                return Err("min() expects closing parenthesis".into());
                            }
                            arg1.min(arg2)
                        }
                        "max" => {
                            if !matches!(self.next(), Some(Token::Comma)) {
                                return Err("max() expects 2 arguments".into());
                            }
                            let arg2 = self.parse_expr()?;
                            if !matches!(self.next(), Some(Token::RParen)) {
                                return Err("max() expects closing parenthesis".into());
                            }
                            arg1.max(arg2)
                        }
                        other => {
                            return Err(format!("Unsupported function: {other}"));
                        }
                    };
                    Ok(result)
                } else {
                    if !self.allowed_vars.contains(&name) {
                        return Err(format!("Unknown variable: {name}"));
                    }
                    let val = self
                        .vars
                        .get(&name)
                        .copied()
                        .ok_or_else(|| format!("Missing test value for variable: {name}"))?;
                    if !val.is_finite() {
                        return Err(format!("Out-of-range value for variable: {name}"));
                    }
                    Ok(val)
                }
            }
            Some(tok) => Err(format!("Unexpected token in expression: {tok:?}")),
            None => Err("Unexpected end of expression".into()),
        }
    }
}

/// Deterministic, allow-listed mathematical expression evaluator (no eval/JS/SQL).
pub fn evaluate_formula(
    expression: &str,
    allowed_variables: &[String],
    inputs: &HashMap<String, f64>,
) -> Result<f64, String> {
    let tokens = tokenize(expression)?;
    let allowed_set: HashSet<String> = allowed_variables.iter().cloned().collect();
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        allowed_vars: &allowed_set,
        vars: inputs,
    };
    let value = parser.parse_expr()?;
    if parser.pos != tokens.len() {
        return Err("Unexpected trailing tokens in expression".into());
    }
    if !value.is_finite() {
        return Err("Calculated result is out of range".into());
    }
    Ok((value * 100.0).round() / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_landed_cost_formula_accurately() {
        let vars = vec![
            "product_cost".into(),
            "freight".into(),
            "insurance".into(),
            "customs_duty".into(),
            "other_costs".into(),
        ];
        let mut inputs = HashMap::new();
        inputs.insert("product_cost".into(), 1000.0);
        inputs.insert("freight".into(), 100.0);
        inputs.insert("insurance".into(), 20.0);
        inputs.insert("customs_duty".into(), 50.0);
        inputs.insert("other_costs".into(), 30.0);

        let result = evaluate_formula(
            "product_cost + freight + insurance + customs_duty + other_costs",
            &vars,
            &inputs,
        )
        .unwrap();
        assert_eq!(result, 1200.0);
    }

    #[test]
    fn rejects_unknown_vars_unsupported_functions_and_div_by_zero() {
        let vars = vec!["a".into(), "b".into()];
        let mut inputs = HashMap::new();
        inputs.insert("a".into(), 10.0);
        inputs.insert("b".into(), 0.0);

        assert!(evaluate_formula("a + unknown_var", &vars, &inputs).is_err());
        assert!(evaluate_formula("eval(a)", &vars, &inputs).is_err());
        assert!(evaluate_formula("a / b", &vars, &inputs).is_err());
        assert!(evaluate_formula("(a + 5", &vars, &inputs).is_err());
    }
}
