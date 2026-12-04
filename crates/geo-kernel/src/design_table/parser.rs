//! Recursive Descent Expression Parser & AST Evaluator for CAD Dimensions.
//!
//! Parses arithmetic operations, function calls, and variable references
//! into an Abstract Syntax Tree (AST) and evaluates them against a symbol table.

use super::lexer::{Lexer, LexerError, Token, UnitType};
use std::collections::{HashMap, HashSet};

/// Binary arithmetic operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Mod,
}

/// Unary arithmetic operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Pos,
}

/// Abstract Syntax Tree (AST) node for mathematical expressions.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Constant numeric value.
    Literal(f64),
    /// Dimension or parameter variable name reference.
    Variable(String),
    /// Unary operation (e.g. `-X`).
    Unary(UnaryOp, Box<Expr>),
    /// Binary arithmetic operation (e.g. `A + B`).
    Binary(Box<Expr>, BinaryOp, Box<Expr>),
    /// Mathematical function invocation (e.g. `sin(Theta)`, `max(A, B)`).
    Function(String, Vec<Expr>),
    /// Physical unit conversion (e.g. `2.5in` converted to mm).
    UnitConversion(Box<Expr>, UnitType),
}

/// Errors occurring during parsing or mathematical evaluation.
#[derive(Debug, Clone, PartialEq)]
pub enum ExpressionError {
    Lexer(LexerError),
    UnexpectedToken(String),
    UnexpectedEof,
    UndefinedVariable(String),
    UnknownFunction(String),
    InvalidArgCount {
        func: String,
        expected: usize,
        got: usize,
    },
    DivisionByZero,
    DomainError(String),
}

impl From<LexerError> for ExpressionError {
    fn from(err: LexerError) -> Self {
        ExpressionError::Lexer(err)
    }
}

impl std::fmt::Display for ExpressionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExpressionError::Lexer(e) => write!(f, "Lexer error: {} at {}", e.message, e.position),
            ExpressionError::UnexpectedToken(s) => write!(f, "Unexpected token: {}", s),
            ExpressionError::UnexpectedEof => write!(f, "Unexpected end of expression"),
            ExpressionError::UndefinedVariable(v) => write!(f, "Undefined variable '{}'", v),
            ExpressionError::UnknownFunction(fn_name) => {
                write!(f, "Unknown function '{}'", fn_name)
            }
            ExpressionError::InvalidArgCount {
                func,
                expected,
                got,
            } => {
                write!(
                    f,
                    "Function '{}' expects {} arguments, got {}",
                    func, expected, got
                )
            }
            ExpressionError::DivisionByZero => write!(f, "Division by zero"),
            ExpressionError::DomainError(msg) => write!(f, "Math domain error: {}", msg),
        }
    }
}

impl std::error::Error for ExpressionError {}

/// Recursive descent parser for CAD expressions.
pub struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, cursor: 0 }
    }

    /// Parses a raw expression string into an AST.
    #[must_use = "handle or propagate the result"]
    pub fn parse_str(input: &str) -> Result<Expr, ExpressionError> {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        let expr = parser.parse_expression()?;
        if parser.cursor < parser.tokens.len() {
            return Err(ExpressionError::UnexpectedToken(format!(
                "{:?}",
                parser.tokens[parser.cursor]
            )));
        }
        Ok(expr)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.cursor)
    }

    fn advance(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.cursor).cloned();
        if tok.is_some() {
            self.cursor += 1;
        }
        tok
    }

    fn match_token(&mut self, target: &Token) -> bool {
        if self.peek() == Some(target) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    /// Entry point: parse lowest precedence addition and subtraction.
    #[must_use = "handle or propagate the result"]
    pub fn parse_expression(&mut self) -> Result<Expr, ExpressionError> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Expr, ExpressionError> {
        let mut left = self.parse_multiplicative()?;

        while let Some(tok) = self.peek() {
            let op = match tok {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, ExpressionError> {
        let mut left = self.parse_power()?;

        while let Some(tok) = self.peek() {
            let op = match tok {
                Token::Star => BinaryOp::Mul,
                Token::Slash => BinaryOp::Div,
                Token::Percent => BinaryOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_power()?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expr, ExpressionError> {
        let left = self.parse_unary()?;

        if self.match_token(&Token::Caret) {
            let right = self.parse_power()?; // Right-associative
            return Ok(Expr::Binary(Box::new(left), BinaryOp::Pow, Box::new(right)));
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, ExpressionError> {
        if self.match_token(&Token::Minus) {
            let expr = self.parse_unary()?;
            return Ok(Expr::Unary(UnaryOp::Neg, Box::new(expr)));
        }
        if self.match_token(&Token::Plus) {
            let expr = self.parse_unary()?;
            return Ok(Expr::Unary(UnaryOp::Pos, Box::new(expr)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, ExpressionError> {
        let tok = self.advance().ok_or(ExpressionError::UnexpectedEof)?;

        let mut expr = match tok {
            Token::Number(val) => Expr::Literal(val),
            Token::Identifier(name) => {
                if self.match_token(&Token::LParen) {
                    // Function call: name(arg1, arg2...)
                    let mut args = Vec::new();
                    if !self.match_token(&Token::RParen) {
                        loop {
                            let arg = self.parse_expression()?;
                            args.push(arg);
                            if self.match_token(&Token::RParen) {
                                break;
                            }
                            if !self.match_token(&Token::Comma) {
                                return Err(ExpressionError::UnexpectedToken(
                                    "Expected ',' or ')' in function call".to_string(),
                                ));
                            }
                        }
                    }
                    Expr::Function(name, args)
                } else {
                    Expr::Variable(name)
                }
            }
            Token::LParen => {
                let inner = self.parse_expression()?;
                if !self.match_token(&Token::RParen) {
                    return Err(ExpressionError::UnexpectedToken("Expected ')'".to_string()));
                }
                inner
            }
            other => return Err(ExpressionError::UnexpectedToken(format!("{:?}", other))),
        };

        // Check if an immediate unit suffix follows (e.g. `Number(50) Unit(Mm)`)
        if let Some(Token::Unit(unit)) = self.peek() {
            let u = *unit;
            self.advance();
            expr = Expr::UnitConversion(Box::new(expr), u);
        }

        Ok(expr)
    }
}

impl Expr {
    /// Evaluates the expression with the given variable symbol table.
    #[must_use = "handle or propagate the result"]
    pub fn evaluate(&self, symbols: &HashMap<String, f64>) -> Result<f64, ExpressionError> {
        match self {
            Expr::Literal(val) => Ok(*val),
            Expr::Variable(name) => {
                // Built-in constants
                match name.to_ascii_lowercase().as_str() {
                    "pi" => Ok(std::f64::consts::PI),
                    "e" => Ok(std::f64::consts::E),
                    _ => symbols
                        .get(name)
                        .copied()
                        .ok_or_else(|| ExpressionError::UndefinedVariable(name.clone())),
                }
            }
            Expr::Unary(op, inner) => {
                let v = inner.evaluate(symbols)?;
                match op {
                    UnaryOp::Neg => Ok(-v),
                    UnaryOp::Pos => Ok(v),
                }
            }
            Expr::Binary(left, op, right) => {
                let l = left.evaluate(symbols)?;
                let r = right.evaluate(symbols)?;
                match op {
                    BinaryOp::Add => Ok(l + r),
                    BinaryOp::Sub => Ok(l - r),
                    BinaryOp::Mul => Ok(l * r),
                    BinaryOp::Div => {
                        if r.abs() < 1e-12 {
                            Err(ExpressionError::DivisionByZero)
                        } else {
                            Ok(l / r)
                        }
                    }
                    BinaryOp::Pow => Ok(l.powf(r)),
                    BinaryOp::Mod => {
                        if r.abs() < 1e-12 {
                            Err(ExpressionError::DivisionByZero)
                        } else {
                            Ok(l % r)
                        }
                    }
                }
            }
            Expr::UnitConversion(inner, unit) => {
                let val = inner.evaluate(symbols)?;
                Ok(unit.to_canonical(val))
            }
            Expr::Function(func_name, args) => {
                let fn_lower = func_name.to_ascii_lowercase();
                match fn_lower.as_str() {
                    "sin" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.sin())
                    }
                    "cos" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.cos())
                    }
                    "tan" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.tan())
                    }
                    "asin" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        let v = args[0].evaluate(symbols)?;
                        if !(-1.0..=1.0).contains(&v) {
                            Err(ExpressionError::DomainError(
                                "asin arg must be in [-1, 1]".into(),
                            ))
                        } else {
                            Ok(v.asin())
                        }
                    }
                    "acos" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        let v = args[0].evaluate(symbols)?;
                        if !(-1.0..=1.0).contains(&v) {
                            Err(ExpressionError::DomainError(
                                "acos arg must be in [-1, 1]".into(),
                            ))
                        } else {
                            Ok(v.acos())
                        }
                    }
                    "atan" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.atan())
                    }
                    "atan2" => {
                        Self::check_arg_count(func_name, args, 2)?;
                        let y = args[0].evaluate(symbols)?;
                        let x = args[1].evaluate(symbols)?;
                        Ok(y.atan2(x))
                    }
                    "sqrt" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        let v = args[0].evaluate(symbols)?;
                        if v < 0.0 {
                            Err(ExpressionError::DomainError(
                                "sqrt of negative number".into(),
                            ))
                        } else {
                            Ok(v.sqrt())
                        }
                    }
                    "abs" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.abs())
                    }
                    "floor" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.floor())
                    }
                    "ceil" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.ceil())
                    }
                    "round" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.round())
                    }
                    "min" => {
                        Self::check_arg_count(func_name, args, 2)?;
                        let a = args[0].evaluate(symbols)?;
                        let b = args[1].evaluate(symbols)?;
                        Ok(a.min(b))
                    }
                    "max" => {
                        Self::check_arg_count(func_name, args, 2)?;
                        let a = args[0].evaluate(symbols)?;
                        let b = args[1].evaluate(symbols)?;
                        Ok(a.max(b))
                    }
                    "deg" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.to_degrees())
                    }
                    "rad" => {
                        Self::check_arg_count(func_name, args, 1)?;
                        Ok(args[0].evaluate(symbols)?.to_radians())
                    }
                    _ => Err(ExpressionError::UnknownFunction(func_name.clone())),
                }
            }
        }
    }

    fn check_arg_count(func: &str, args: &[Expr], expected: usize) -> Result<(), ExpressionError> {
        if args.len() != expected {
            Err(ExpressionError::InvalidArgCount {
                func: func.to_string(),
                expected,
                got: args.len(),
            })
        } else {
            Ok(())
        }
    }

    /// Recursively collects all variable names referenced by this expression.
    pub fn collect_variables(&self, vars: &mut HashSet<String>) {
        match self {
            Expr::Literal(_) => {}
            Expr::Variable(name) => {
                let lower = name.to_ascii_lowercase();
                if lower != "pi" && lower != "e" {
                    vars.insert(name.clone());
                }
            }
            Expr::Unary(_, inner) => inner.collect_variables(vars),
            Expr::Binary(left, _, right) => {
                left.collect_variables(vars);
                right.collect_variables(vars);
            }
            Expr::UnitConversion(inner, _) => inner.collect_variables(vars),
            Expr::Function(_, args) => {
                for arg in args {
                    arg.collect_variables(vars);
                }
            }
        }
    }
}
