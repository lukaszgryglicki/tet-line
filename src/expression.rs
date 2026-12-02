use num_complex::{Complex64 as C, ComplexFloat};

#[derive(Clone, Debug)]
pub struct Expression {
    source: String,
    root: Expr,
}

impl Expression {
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut parser = Parser {
            tokens: tokenize(source)?,
            pos: 0,
        };
        let root = parser.expression(0)?;
        if !matches!(parser.current(), TokenKind::End) {
            return Err(parser.error("expected end of expression"));
        }
        Ok(Self {
            source: source.to_owned(),
            root,
        })
    }

    pub fn tetration(base: C) -> Self {
        Self {
            source: format!("({base})^^x"),
            root: Expr::Binary(
                BinaryOp::Tet,
                Box::new(Expr::Constant(base)),
                Box::new(Expr::Variable),
            ),
        }
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn uses_tet(&self) -> bool {
        self.root.uses_tet()
    }

    pub fn uses_variable(&self) -> bool {
        self.root.uses_variable()
    }

    pub fn evaluate<E>(
        &self,
        x: C,
        tet: &mut impl FnMut(Operation, C, C) -> Result<C, E>,
    ) -> Result<C, E> {
        self.root.evaluate(x, tet)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operation {
    /// (base, height) -> base^^height
    Tetration,
    /// (base, value) -> the height with base^^height = value
    SuperLog,
    /// (value, height) -> the base with base^^height = value
    SuperRoot,
    /// (base, height) -> base^^^height
    Pentation,
    /// (base, value) -> the height with base^^^height = value
    PentaLog,
    /// (value, height) -> the base with base^^^height = value
    PentaRoot,
}

#[derive(Clone, Debug)]
enum Expr {
    Constant(C),
    Variable,
    Negate(Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Function(String, Vec<Expr>),
}

impl Expr {
    fn uses_tet(&self) -> bool {
        match self {
            Self::Constant(_) | Self::Variable => false,
            Self::Negate(arg) => arg.uses_tet(),
            Self::Binary(op, left, right) => {
                matches!(op, BinaryOp::Tet | BinaryOp::Pen) || left.uses_tet() || right.uses_tet()
            }
            Self::Function(name, args) => {
                solver_operation(name).is_some() || args.iter().any(Self::uses_tet)
            }
        }
    }

    fn uses_variable(&self) -> bool {
        match self {
            Self::Constant(_) => false,
            Self::Variable => true,
            Self::Negate(arg) => arg.uses_variable(),
            Self::Binary(_, left, right) => left.uses_variable() || right.uses_variable(),
            Self::Function(_, args) => args.iter().any(Self::uses_variable),
        }
    }

    fn evaluate<E>(
        &self,
        x: C,
        tet: &mut impl FnMut(Operation, C, C) -> Result<C, E>,
    ) -> Result<C, E> {
        let value = match self {
            Self::Constant(value) => *value,
            Self::Variable => x,
            Self::Negate(arg) => -arg.evaluate(x, tet)?,
            Self::Binary(op, left, right) => {
                let a = left.evaluate(x, tet)?;
                let b = right.evaluate(x, tet)?;
                match op {
                    BinaryOp::Add => a + b,
                    BinaryOp::Sub => a - b,
                    BinaryOp::Mul => a * b,
                    BinaryOp::Div => a / b,
                    BinaryOp::Pow => a.powc(b),
                    BinaryOp::Tet => tet(Operation::Tetration, a, b)?,
                    BinaryOp::Pen => tet(Operation::Pentation, a, b)?,
                    BinaryOp::Zer => beside(a, b, 1.0),
                }
            }
            Self::Function(name, args) => {
                let mut values = [C::new(0.0, 0.0); 3];
                for (value, arg) in values.iter_mut().zip(args) {
                    *value = arg.evaluate(x, tet)?;
                }
                match solver_operation(name) {
                    Some(operation) => tet(operation, values[0], values[1])?,
                    None => eval_function(name, &values[..args.len()]),
                }
            }
        };
        Ok(unsigned_zeros(value))
    }
}

/// A zero part has no sign, as in `tet`: `-4` is `-4 + 0i`, on the upper side of
/// the branch cuts, so `sqrt(-4)` is `2i` and `ln(-1)` is `pi i`.
fn unsigned_zeros(value: C) -> C {
    let part = |part: f64| if part == 0.0 { 0.0 } else { part };
    C::new(part(value.re), part(value.im))
}

fn solver_operation(name: &str) -> Option<Operation> {
    match name {
        "tet" => Some(Operation::Tetration),
        "slog" | "ate" => Some(Operation::SuperLog),
        "ssrt" | "sroot" => Some(Operation::SuperRoot),
        "pen" => Some(Operation::Pentation),
        "plog" => Some(Operation::PentaLog),
        "proot" => Some(Operation::PentaRoot),
        _ => None,
    }
}

/// Zeration `a∘b = b + 1` and its inverse `zlog(a, c) = c - 1`: the successor or the
/// predecessor of the second operand. The first one is only computed and, as in `tet`,
/// has to have a value.
fn beside(first: C, second: C, step: f64) -> C {
    if first.is_nan() {
        C::new(f64::NAN, f64::NAN)
    } else {
        second + step
    }
}

/// `w` with its imaginary part in `(-pi, pi]`: the principal logarithm of `e^w`.
fn principal(w: C) -> C {
    use std::f64::consts::{PI, TAU};
    let mut im = w.im - (w.im / TAU).round() * TAU;
    if im <= -PI {
        im += TAU;
    } else if im > PI {
        im -= TAU;
    }
    C::new(w.re, im)
}

/// Logarithmic zeration `log_b(b^x + b^y)` and, without `sum`, its inverse
/// `log_b(b^x - b^y)`, with principal logarithms. As in `tet` the larger power is taken
/// out, so that neither can overflow: with `u = x Log b` and `v = y Log b` they are
/// `Log(e^u +- e^v) / Log b`.
fn log_zeration(x: C, y: C, base: C, sum: bool) -> C {
    let rate = base.ln();
    let (u, v) = (x * rate, y * rate);
    if u.im == 0.0 && v.im == 0.0 && rate.im == 0.0 {
        // Real powers of a positive base: a small difference of them keeps its digits.
        let (large, small) = if u.re >= v.re {
            (u.re, v.re)
        } else {
            (v.re, u.re)
        };
        let gap = small - large;
        let rest = if sum {
            gap.exp().ln_1p()
        } else {
            (-gap.exp_m1()).ln()
        };
        // A smaller power minus a larger one: the logarithm of a negative number.
        let turn = if sum || u.re >= v.re {
            0.0
        } else {
            std::f64::consts::PI
        };
        return C::new(large + rest, turn) / rate.re;
    }
    let first = u.re >= v.re;
    let (large, small) = if first { (u, v) } else { (v, u) };
    let power = (small - large).exp();
    let inner = match (sum, first) {
        (true, _) => power + 1.0,
        (false, true) => -power + 1.0,
        (false, false) => power - 1.0,
    };
    principal(large + unsigned_zeros(inner).ln()) / rate
}

fn eval_function(name: &str, args: &[C]) -> C {
    let a = args[0];
    let one = C::new(1.0, 0.0);
    match name {
        "abs" | "mag" | "mod" | "norm" | "polar_r" | "radius" => C::new(a.norm(), 0.0),
        "abs2" | "mag2" | "norm_sqr" | "normsq" => C::new(a.norm_sqr(), 0.0),
        "l1_norm" | "l1" | "manhattan" | "taxicab" => C::new(a.l1_norm(), 0.0),
        "arg" | "phase" | "polar_theta" | "theta" => C::new(a.arg(), 0.0),
        "to_polar" => {
            let (r, theta) = a.to_polar();
            C::new(r, theta)
        }
        "re" | "real" => C::new(a.re, 0.0),
        "im" | "imag" => C::new(a.im, 0.0),
        "conj" | "conjugate" => a.conj(),
        "inv" => a.inv(),
        "recip" | "inverse" => a.recip(),
        "finv" => a.finv(),
        "is_nan" | "isnan" => bool_to_complex(a.is_nan()),
        "is_infinite" | "isinf" | "isinfinite" => bool_to_complex(a.is_infinite()),
        "is_finite" | "isfinite" => bool_to_complex(a.is_finite()),
        "is_normal" | "isnormal" => bool_to_complex(a.is_normal()),
        "sgn" | "sign" | "signum" => {
            let norm = a.norm();
            if norm == 0.0 {
                C::new(0.0, 0.0)
            } else {
                a / norm
            }
        }
        "cis" => C::cis(a.re),
        "exp" => a.exp(),
        "exp2" => a.exp2(),
        "expf" => a.expf(args[1].re),
        "ln" => a.ln(),
        "log" => {
            if args.len() == 1 {
                a.ln()
            } else {
                a.ln() / args[1].ln()
            }
        }
        "log2" => a.log2(),
        "log10" => a.log10(),
        "sqrt" => a.sqrt(),
        "cbrt" => a.cbrt(),
        "sqr" | "square" => a * a,
        "sin" => a.sin(),
        "cos" => a.cos(),
        "tan" => a.tan(),
        "asin" | "arcsin" => a.asin(),
        "acos" | "arccos" => a.acos(),
        "atan" | "arctan" => a.atan(),
        "sinh" => a.sinh(),
        "cosh" => a.cosh(),
        "tanh" => a.tanh(),
        "asinh" | "arcsinh" => a.asinh(),
        "acosh" | "arccosh" => a.acosh(),
        "atanh" | "arctanh" => a.atanh(),
        "sec" => one / a.cos(),
        "csc" => one / a.sin(),
        "cot" => one / a.tan(),
        "sech" => one / a.cosh(),
        "csch" => one / a.sinh(),
        "coth" => one / a.tanh(),
        "pow" | "powc" => a.powc(args[1]),
        "powf" => a.powf(args[1].re),
        "powi" => a.powi(complex_to_i32(args[1])),
        "powu" => a.powu(complex_to_u32(args[1])),
        "root" => a.powc(one / args[1]),
        "scale" => a.scale(args[1].re),
        "unscale" => a.unscale(args[1].re),
        "fdiv" => a.fdiv(args[1]),
        "complex" | "rect" | "new" => C::new(a.re, args[1].re),
        "polar" | "from_polar" => C::from_polar(a.re, args[1].re),
        "floor" => C::new(a.re.floor(), a.im.floor()),
        "ceil" => C::new(a.re.ceil(), a.im.ceil()),
        "round" => C::new(a.re.round(), a.im.round()),
        "trunc" => C::new(a.re.trunc(), a.im.trunc()),
        "frac" | "fract" => C::new(a.re.fract(), a.im.fract()),
        "minabs" => {
            if a.norm() <= args[1].norm() {
                a
            } else {
                args[1]
            }
        }
        "maxabs" => {
            if a.norm() >= args[1].norm() {
                a
            } else {
                args[1]
            }
        }
        "avg" => (a + args[1]) / 2.0,
        "gamma" | "tgamma" => complex_gamma(a),
        "factorial" | "fact" => complex_gamma(a + one),
        "zer" | "hyp0" => beside(a, args[1], 1.0),
        "zlog" => beside(a, args[1], -1.0),
        "lzer" => log_zeration(a, args[1], args[2], true),
        "lzinv" => log_zeration(a, args[1], args[2], false),
        _ => unreachable!("function names are validated while parsing"),
    }
}

fn complex_gamma(z: C) -> C {
    // Lanczos (g = 7), with reflection for Re(z) < 0.5.
    #[allow(clippy::excessive_precision)]
    const COEFFICIENTS: [f64; 9] = [
        0.99999999999980993,
        676.5203681218851,
        -1259.1392167224028,
        771.32342877765313,
        -176.61502916214059,
        12.507343278686905,
        -0.13857109526572012,
        9.9843695780195716e-6,
        1.5056327351493116e-7,
    ];
    let pi = std::f64::consts::PI;
    if z.re < 0.5 {
        pi / ((z * pi).sin() * complex_gamma(C::new(1.0, 0.0) - z))
    } else {
        let z = z - 1.0;
        let mut sum = C::new(COEFFICIENTS[0], 0.0);
        for (i, coefficient) in COEFFICIENTS.iter().enumerate().skip(1) {
            sum += coefficient / (z + i as f64);
        }
        let t = z + 7.5;
        (2.0 * pi).sqrt() * t.powc(z + 0.5) * (-t).exp() * sum
    }
}

fn bool_to_complex(value: bool) -> C {
    C::new(if value { 1.0 } else { 0.0 }, 0.0)
}

fn complex_to_i32(value: C) -> i32 {
    if value.re.is_finite() {
        value.re.round() as i32
    } else {
        0
    }
}

fn complex_to_u32(value: C) -> u32 {
    if value.re.is_finite() {
        value.re.round() as u32
    } else {
        0
    }
}

fn function_arity(name: &str) -> Option<(usize, usize)> {
    match name {
        "abs" | "mag" | "mod" | "norm" | "abs2" | "mag2" | "norm_sqr" | "normsq" | "l1_norm"
        | "l1" | "manhattan" | "taxicab" | "arg" | "phase" | "to_polar" | "polar_r" | "radius"
        | "polar_theta" | "theta" | "re" | "real" | "im" | "imag" | "conj" | "conjugate"
        | "inv" | "recip" | "inverse" | "finv" | "is_nan" | "isnan" | "is_infinite" | "isinf"
        | "isinfinite" | "is_finite" | "isfinite" | "is_normal" | "isnormal" | "sgn" | "sign"
        | "signum" | "cis" | "exp" | "exp2" | "ln" | "log2" | "log10" | "sqrt" | "cbrt" | "sqr"
        | "square" | "sin" | "cos" | "tan" | "asin" | "arcsin" | "acos" | "arccos" | "atan"
        | "arctan" | "sinh" | "cosh" | "tanh" | "asinh" | "arcsinh" | "acosh" | "arccosh"
        | "atanh" | "arctanh" | "sec" | "csc" | "cot" | "sech" | "csch" | "coth" | "floor"
        | "ceil" | "round" | "trunc" | "frac" | "fract" | "gamma" | "tgamma" | "factorial"
        | "fact" => Some((1, 1)),
        "pow" | "powc" | "powf" | "powi" | "powu" | "root" | "scale" | "unscale" | "fdiv"
        | "complex" | "rect" | "new" | "polar" | "from_polar" | "minabs" | "maxabs" | "avg"
        | "expf" | "tet" | "slog" | "ate" | "ssrt" | "sroot" | "pen" | "plog" | "proot" | "zer"
        | "hyp0" | "zlog" => Some((2, 2)),
        "lzer" | "lzinv" => Some((3, 3)),
        "log" => Some((1, 2)),
        _ => None,
    }
}

const NAMED_CONSTANTS: [(&[&str], f64); 39] = [
    (&["phi", "\u{3c6}", "golden"], 1.618033988749895),
    (&["gamma", "\u{3b3}", "eulergamma"], 0.5772156649015329),
    (&["catalan"], 0.915965594177219),
    (&["apery", "zeta3"], 1.2020569031595942),
    (&["zeta2", "basel"], 1.6449340668482264),
    (&["ln2"], std::f64::consts::LN_2),
    (&["ln10"], std::f64::consts::LN_10),
    (&["sqrt2", "\u{221a}2"], std::f64::consts::SQRT_2),
    (&["sqrt3", "\u{221a}3"], 1.7320508075688772),
    (&["sqrt5", "\u{221a}5"], 2.23606797749979),
    (&["sqrtpi", "\u{221a}\u{3c0}"], 1.772453850905516),
    (&["halfpi"], std::f64::consts::FRAC_PI_2),
    (&["eta", "\u{3b7}", "towermax"], 1.444667861009766),
    (&["towermin"], 0.06598803584531254),
    (&["einv"], 0.36787944117144233),
    (&["omega", "\u{3a9}"], 0.5671432904097838),
    (&["dottie"], 0.7390851332151607),
    (&["gelfond"], 23.14069263277927),
    (&["gelfondschneider"], 2.665144142690225),
    (&["ramanujan"], 2.6253741264076874e17),
    (&["silver"], 2.414213562373095),
    (&["plastic"], 1.324717957244746),
    (&["supergolden"], 1.465571231876768),
    (&["tribonacci"], 1.8392867552141612),
    (&["lemniscate", "\u{3d6}"], 2.6220575542921196),
    (&["gauss"], 0.8346268416740732),
    (&["levy"], 3.2758229187218113),
    (&["khinchin"], 2.6854520010653062),
    (&["erdosborwein"], 1.6066951524152917),
    (&["cahen"], 0.643410546288338),
    (&["recfib"], 3.3598856662431777),
    (&["gompertz"], 0.5963473623231941),
    (&["soldner"], 1.451369234883381),
    (&["laplace"], 0.6627434193491816),
    (&["parabolic"], 2.295587149392638),
    (&["deg", "degree"], 0.017453292519943295),
    (&["niven"], 1.7052111401053678),
    (&["twinprime"], 0.6601618158468696),
    (&["mertens"], 0.26149721284764277),
];

fn named_constant(name: &str) -> Option<Expr> {
    NAMED_CONSTANTS
        .iter()
        .find(|(names, _)| names.contains(&name))
        .map(|&(_, value)| Expr::Constant(C::new(value, 0.0)))
}

#[derive(Clone, Copy, Debug)]
enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Tet,
    Pen,
    Zer,
}

#[derive(Debug)]
struct Token {
    kind: TokenKind,
    pos: usize,
}

#[derive(Clone, Debug)]
enum TokenKind {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Tet,
    Pen,
    Zer,
    LParen,
    RParen,
    Comma,
    End,
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn expression(&mut self, min_precedence: u8) -> Result<Expr, String> {
        let mut left = match self.current() {
            TokenKind::Plus => {
                self.bump();
                self.expression(3)?
            }
            TokenKind::Minus => {
                self.bump();
                Expr::Negate(Box::new(self.expression(3)?))
            }
            _ => self.primary()?,
        };
        loop {
            let (op, precedence, right_associative, implicit) = match self.current() {
                TokenKind::Plus => (BinaryOp::Add, 1, false, false),
                TokenKind::Minus => (BinaryOp::Sub, 1, false, false),
                TokenKind::Star => (BinaryOp::Mul, 2, false, false),
                TokenKind::Slash => (BinaryOp::Div, 2, false, false),
                TokenKind::Zer => (BinaryOp::Zer, 0, false, false),
                TokenKind::Caret => (BinaryOp::Pow, 4, true, false),
                TokenKind::Tet => (BinaryOp::Tet, 5, true, false),
                TokenKind::Pen => (BinaryOp::Pen, 6, true, false),
                TokenKind::Number(_) | TokenKind::Ident(_) | TokenKind::LParen => {
                    (BinaryOp::Mul, 2, false, true)
                }
                _ => break,
            };
            if precedence < min_precedence {
                break;
            }
            if !implicit {
                self.bump();
            }
            let right = self.expression(precedence + u8::from(!right_associative))?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.current().clone() {
            TokenKind::Number(value) => {
                self.bump();
                Ok(Expr::Constant(C::new(value, 0.0)))
            }
            TokenKind::Ident(name) => {
                let name = if name == "\u{3c0}" {
                    "pi".to_owned()
                } else {
                    name.to_ascii_lowercase()
                };
                if let Some((min, max)) = function_arity(&name) {
                    self.bump();
                    if !matches!(self.current(), TokenKind::LParen) {
                        return named_constant(&name)
                            .ok_or_else(|| self.error("expected `(` after function name"));
                    }
                    self.bump();
                    let mut args = Vec::new();
                    if !matches!(self.current(), TokenKind::RParen) {
                        loop {
                            args.push(self.expression(0)?);
                            if !matches!(self.current(), TokenKind::Comma) {
                                break;
                            }
                            self.bump();
                        }
                    }
                    self.close_parenthesis()?;
                    if !(min..=max).contains(&args.len()) {
                        return Err(self.error(&format!(
                            "wrong number of arguments for `{name}`: got {}",
                            args.len()
                        )));
                    }
                    Ok(Expr::Function(name, args))
                } else {
                    let expr = match name.as_str() {
                        "x" | "z" => Expr::Variable,
                        "i" | "j" => Expr::Constant(C::new(0.0, 1.0)),
                        "pi" => Expr::Constant(C::new(std::f64::consts::PI, 0.0)),
                        "tau" | "\u{3c4}" => Expr::Constant(C::new(std::f64::consts::TAU, 0.0)),
                        "e" => Expr::Constant(C::new(std::f64::consts::E, 0.0)),
                        "inf" | "infinity" => Expr::Constant(C::new(f64::INFINITY, 0.0)),
                        "nan" => Expr::Constant(C::new(f64::NAN, 0.0)),
                        _ => named_constant(&name)
                            .ok_or_else(|| self.error(&format!("unknown identifier `{name}`")))?,
                    };
                    self.bump();
                    Ok(expr)
                }
            }
            TokenKind::LParen => {
                self.bump();
                let expr = self.expression(0)?;
                self.close_parenthesis()?;
                Ok(expr)
            }
            _ => Err(self.error("expected a number, variable, function call, or `(`")),
        }
    }

    fn close_parenthesis(&mut self) -> Result<(), String> {
        if !matches!(self.current(), TokenKind::RParen) {
            return Err(self.error("expected `)`"));
        }
        self.bump();
        Ok(())
    }

    fn current(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
    }

    fn bump(&mut self) {
        if !matches!(self.current(), TokenKind::End) {
            self.pos += 1;
        }
    }

    fn error(&self, message: &str) -> String {
        format!("{message} at byte {}", self.tokens[self.pos].pos)
    }
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<_> = input.char_indices().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (pos, ch) = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        let kind = match ch {
            '+' => TokenKind::Plus,
            '-' | '\u{2212}' => TokenKind::Minus,
            '*' | '\u{b7}' => TokenKind::Star,
            '/' | '\u{f7}' => TokenKind::Slash,
            '^' => {
                let carets = chars[i..].iter().take_while(|&&(_, c)| c == '^').count();
                match carets {
                    1 => TokenKind::Caret,
                    2 => {
                        i += 1;
                        TokenKind::Tet
                    }
                    _ => {
                        i += 2;
                        TokenKind::Pen
                    }
                }
            }
            '\u{2218}' => TokenKind::Zer,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            ',' => TokenKind::Comma,
            _ if ch.is_ascii_digit()
                || (ch == '.' && chars.get(i + 1).is_some_and(|&(_, c)| c.is_ascii_digit())) =>
            {
                let end = consume_number(&chars, i);
                let end_byte = chars.get(end).map_or(input.len(), |&(byte, _)| byte);
                let text = &input[pos..end_byte];
                i = end - 1;
                TokenKind::Number(
                    text.parse()
                        .map_err(|_| format!("invalid number `{text}` at byte {pos}"))?,
                )
            }
            _ if ch == '_' || ch == '\u{221a}' || ch.is_alphabetic() => {
                let mut end = i + 1;
                while chars
                    .get(end)
                    .is_some_and(|&(_, c)| c == '_' || c.is_alphanumeric())
                {
                    end += 1;
                }
                let end_byte = chars.get(end).map_or(input.len(), |&(byte, _)| byte);
                i = end - 1;
                TokenKind::Ident(input[pos..end_byte].to_owned())
            }
            _ => return Err(format!("unexpected character `{ch}` at byte {pos}")),
        };
        tokens.push(Token { kind, pos });
        i += 1;
    }
    tokens.push(Token {
        kind: TokenKind::End,
        pos: input.len(),
    });
    Ok(tokens)
}

fn consume_number(chars: &[(usize, char)], mut i: usize) -> usize {
    while chars.get(i).is_some_and(|&(_, c)| c.is_ascii_digit()) {
        i += 1;
    }
    if chars.get(i).is_some_and(|&(_, c)| c == '.') {
        i += 1;
        while chars.get(i).is_some_and(|&(_, c)| c.is_ascii_digit()) {
            i += 1;
        }
    }
    if chars.get(i).is_some_and(|&(_, c)| matches!(c, 'e' | 'E')) {
        let mut exponent = i + 1;
        if chars
            .get(exponent)
            .is_some_and(|&(_, c)| matches!(c, '+' | '-'))
        {
            exponent += 1;
        }
        if chars
            .get(exponent)
            .is_some_and(|&(_, c)| c.is_ascii_digit())
        {
            i = exponent + 1;
            while chars.get(i).is_some_and(|&(_, c)| c.is_ascii_digit()) {
                i += 1;
            }
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(source: &str, x: C) -> C {
        Expression::parse(source)
            .unwrap()
            .evaluate(x, &mut |_, _, _| Err("unexpected tetration"))
            .unwrap()
    }

    fn assert_close(actual: C, expected: C) {
        assert!(
            (actual - expected).norm() < 1e-10,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn arithmetic_matches_drawer_precedence_and_implicit_multiplication() {
        for (source, expected) in [
            ("2+3*4", 14.0),
            ("(2+3)*4", 20.0),
            ("2^3^2", 512.0),
            ("-2^2", -4.0),
            ("(-2)^2", 4.0),
            ("2^-2^2", 0.0625),
            ("6/3/2", 1.0),
            ("2x", 6.0),
            ("(x+1)(x-1)", 8.0),
            ("2cos(0)x", 6.0),
            ("x(x-1)", 6.0),
            ("3(2)", 6.0),
            ("1e-3 + .5E+1", 5.001),
            ("2e", 2.0 * std::f64::consts::E),
            ("3\u{b7}4\u{2212}6\u{f7}2", 9.0),
        ] {
            assert_close(eval(source, C::new(3.0, 0.0)), C::new(expected, 0.0));
        }
    }

    #[test]
    fn complex_constants_variables_and_functions_match_the_drawer() {
        let x = C::new(0.7, 0.3);
        for (source, expected) in [
            ("x", x),
            ("Z", x),
            ("i*j", C::new(-1.0, 0.0)),
            ("tau/2-\u{3c0}", C::new(0.0, 0.0)),
            ("exp(i*pi)", C::new(-1.0, 0.0)),
            ("sin(x)^2+cos(x)^2", C::new(1.0, 0.0)),
            ("ln(exp(x))", x),
            ("conj(x)", x.conj()),
            ("REAL(x)+i*IMAG(x)", x),
            ("abs(3+4i)", C::new(5.0, 0.0)),
            ("log(8,2)", C::new(3.0, 0.0)),
            ("pow(i,2)", C::new(-1.0, 0.0)),
            ("root(-1,2)", C::new(0.0, 1.0)),
            ("root(complex(-1,0),2)", C::new(0.0, 1.0)),
            ("polar(2,pi/2)", C::new(0.0, 2.0)),
            ("complex(2,-3)", C::new(2.0, -3.0)),
            ("sqrt(-4)", C::new(0.0, 2.0)),
            ("sqrt(complex(-4,0))", C::new(0.0, 2.0)),
            ("cbrt(8)", C::new(2.0, 0.0)),
        ] {
            assert_close(eval(source, x), expected);
        }
    }

    #[test]
    fn zero_parts_have_no_sign_so_negative_reals_take_the_principal_values() {
        let x = C::new(4.0, 0.0);
        let half_turn = std::f64::consts::PI;
        let cube_root = C::new(1.0, 3.0_f64.sqrt());
        for (source, expected) in [
            ("sqrt(-x)", C::new(0.0, 2.0)),
            ("sqrt(x/-1)", C::new(0.0, 2.0)),
            ("sqrt(-2*-2 - 8)", C::new(0.0, 2.0)),
            ("sqrt(conj(-x))", C::new(0.0, 2.0)),
            ("ln(-1)", C::new(0.0, half_turn)),
            ("arg(-x)", C::new(half_turn, 0.0)),
            ("(-8)^(1/3)", cube_root),
            ("cbrt(-8)", cube_root),
        ] {
            assert_close(eval(source, x), expected);
        }
        for source in ["-0", "-0i", "0*-x", "conj(x)", "-x + x"] {
            let value = eval(source, x);
            assert!(
                value.re.is_sign_positive() && value.im.is_sign_positive(),
                "{source}: {value:?}"
            );
        }
    }

    #[test]
    fn named_constants_and_their_aliases_resolve_to_the_reference_values() {
        // Parsed decimal text: some of these as float literals trip clippy::approx_constant.
        for (names, value) in [
            ("pi \u{3c0}", "3.141592653589793"),
            ("e", "2.718281828459045"),
            ("tau \u{3c4}", "6.283185307179586"),
            ("phi \u{3c6} golden", "1.618033988749895"),
            ("gamma \u{3b3} eulergamma", "0.5772156649015329"),
            ("catalan", "0.915965594177219"),
            ("apery zeta3", "1.2020569031595942"),
            ("zeta2 basel", "1.6449340668482264"),
            ("ln2", "0.6931471805599453"),
            ("ln10", "2.302585092994046"),
            ("sqrt2 \u{221a}2", "1.4142135623730951"),
            ("sqrt3 \u{221a}3", "1.7320508075688772"),
            ("sqrt5 \u{221a}5", "2.23606797749979"),
            ("sqrtpi \u{221a}\u{3c0}", "1.772453850905516"),
            ("halfpi", "1.5707963267948966"),
            ("eta \u{3b7} towermax", "1.444667861009766"),
            ("towermin", "0.06598803584531254"),
            ("einv", "0.36787944117144233"),
            ("omega \u{3a9}", "0.5671432904097838"),
            ("dottie", "0.7390851332151607"),
            ("gelfond", "23.14069263277927"),
            ("gelfondschneider", "2.665144142690225"),
            ("ramanujan", "2.6253741264076874e+17"),
            ("silver", "2.414213562373095"),
            ("plastic", "1.324717957244746"),
            ("supergolden", "1.465571231876768"),
            ("tribonacci", "1.8392867552141612"),
            ("lemniscate \u{3d6}", "2.6220575542921196"),
            ("gauss", "0.8346268416740732"),
            ("levy", "3.2758229187218113"),
            ("khinchin", "2.6854520010653062"),
            ("erdosborwein", "1.6066951524152917"),
            ("cahen", "0.643410546288338"),
            ("recfib", "3.3598856662431777"),
            ("gompertz", "0.5963473623231941"),
            ("soldner", "1.451369234883381"),
            ("laplace", "0.6627434193491816"),
            ("parabolic", "2.295587149392638"),
            ("deg degree", "0.017453292519943295"),
            ("niven", "1.7052111401053678"),
            ("twinprime", "0.6601618158468696"),
            ("mertens", "0.26149721284764277"),
        ] {
            let value: f64 = value.parse().unwrap();
            for name in names.split(' ') {
                for source in [name.to_owned(), name.to_ascii_uppercase()] {
                    let actual = eval(&source, C::new(0.0, 0.0));
                    assert_eq!(
                        (actual.re.to_bits(), actual.im),
                        (value.to_bits(), 0.0),
                        "{source}"
                    );
                }
            }
        }
    }

    #[test]
    fn named_constants_combine_with_operators_functions_and_implicit_multiplication() {
        let x = C::new(3.0, 0.0);
        assert_eq!(eval("2*pi", x), eval("tau", x));
        for (source, expected) in [
            ("eta^e", std::f64::consts::E),
            ("-towermin", -0.06598803584531254),
            ("phi^2 - phi - 1", 0.0),
            ("omega*exp(omega)", 1.0),
            ("cos(dottie) - dottie", 0.0),
            ("90deg/halfpi", 1.0),
            ("2sqrt2 - \u{221a}2 x + silver", 1.0),
            ("ln(gelfond)/\u{3c0}", 1.0),
        ] {
            assert_close(eval(source, x), C::new(expected, 0.0));
        }
    }

    #[test]
    fn gamma_is_the_function_before_a_parenthesis_and_the_constant_elsewhere() {
        let x = C::new(3.0, 0.0);
        for (source, expected) in [
            ("gamma(5)", 24.0),
            ("2gamma (x)", 4.0),
            ("gamma", 0.5772156649015329),
            ("GAMMA*2 - 2eulergamma", 0.0),
            ("gamma^2 - \u{3b3}(gamma)", 0.0),
            ("gamma(gamma + 4 - eulergamma)", 6.0),
        ] {
            assert_close(eval(source, x), C::new(expected, 0.0));
        }
    }

    #[test]
    fn unknown_identifiers_and_bare_function_names_still_fail_as_before() {
        for (source, error) in [
            ("bogus", "unknown identifier `bogus` at byte 0"),
            ("2*sqrt7", "unknown identifier `sqrt7` at byte 2"),
            ("goldenratio", "unknown identifier `goldenratio` at byte 0"),
            ("\u{221a}7", "unknown identifier `\u{221a}7` at byte 0"),
            ("tgamma", "expected `(` after function name at byte 6"),
            ("sin + 1", "expected `(` after function name at byte 4"),
        ] {
            assert_eq!(Expression::parse(source).unwrap_err(), error, "{source}");
        }
    }

    #[test]
    fn reports_variables_anywhere_in_an_expression() {
        for source in ["x", "-Z", "2pi + sin(1 - x)", "2^^(1/z)", "slog(e, x)"] {
            assert!(
                Expression::parse(source).unwrap().uses_variable(),
                "{source}"
            );
        }
        for source in ["2pi", "-sqrt(2) + i", "eta^^2", "ssrt(pi, gamma(3))"] {
            assert!(
                !Expression::parse(source).unwrap().uses_variable(),
                "{source}"
            );
        }
    }

    #[test]
    fn supports_function_aliases_and_the_remaining_complex_operations() {
        let x = C::new(0.7, 0.3);
        for (names, args, expected) in [
            (
                &["abs", "mag", "mod", "norm", "polar_r", "radius"][..],
                "3+4i",
                C::new(5.0, 0.0),
            ),
            (
                &["abs2", "mag2", "norm_sqr", "normsq"][..],
                "3+4i",
                C::new(25.0, 0.0),
            ),
            (
                &["l1_norm", "l1", "manhattan", "taxicab"][..],
                "-3+4i",
                C::new(7.0, 0.0),
            ),
            (
                &["arg", "phase", "polar_theta", "theta"][..],
                "i",
                C::new(std::f64::consts::FRAC_PI_2, 0.0),
            ),
            (&["re", "real"][..], "x", C::new(x.re, 0.0)),
            (&["im", "imag"][..], "x", C::new(x.im, 0.0)),
            (&["conj", "conjugate"][..], "x", x.conj()),
            (
                &["inv", "recip", "inverse", "finv"][..],
                "x",
                C::new(1.0, 0.0) / x,
            ),
            (&["sgn", "sign", "signum"][..], "3+4i", C::new(0.6, 0.8)),
            (&["ln", "log"][..], "x", x.ln()),
            (&["sqr", "square"][..], "x", x * x),
            (&["asin", "arcsin"][..], "x", x.asin()),
            (&["acos", "arccos"][..], "x", x.acos()),
            (&["atan", "arctan"][..], "x", x.atan()),
            (&["asinh", "arcsinh"][..], "x", x.asinh()),
            (&["acosh", "arccosh"][..], "x", x.acosh()),
            (&["atanh", "arctanh"][..], "x", x.atanh()),
            (&["pow", "powc"][..], "x,1+i", x.powc(C::new(1.0, 1.0))),
            (&["complex", "rect", "new"][..], "2,3", C::new(2.0, 3.0)),
            (&["polar", "from_polar"][..], "2,0", C::new(2.0, 0.0)),
            (&["frac", "fract"][..], "1.25-2.5i", C::new(0.25, -0.5)),
            (&["gamma", "tgamma"][..], "5", C::new(24.0, 0.0)),
            (&["factorial", "fact"][..], "4", C::new(24.0, 0.0)),
        ] {
            for name in names {
                assert_close(eval(&format!("{name}({args})"), x), expected);
            }
        }
        for (source, expected) in [
            ("to_polar(3+4i)", C::new(5.0, 4.0_f64.atan2(3.0))),
            ("sign(0)", C::new(0.0, 0.0)),
            ("cis(pi)", C::new(-1.0, 0.0)),
            ("exp2(x)", x.exp2()),
            ("expf(x,3)", x.expf(3.0)),
            ("log2(x)", x.log2()),
            ("log10(x)", x.log10()),
            ("tan(x)", x.tan()),
            ("sinh(x)", x.sinh()),
            ("cosh(x)", x.cosh()),
            ("tanh(x)", x.tanh()),
            ("sec(x)", C::new(1.0, 0.0) / x.cos()),
            ("csc(x)", C::new(1.0, 0.0) / x.sin()),
            ("cot(x)", C::new(1.0, 0.0) / x.tan()),
            ("sech(x)", C::new(1.0, 0.0) / x.cosh()),
            ("csch(x)", C::new(1.0, 0.0) / x.sinh()),
            ("coth(x)", C::new(1.0, 0.0) / x.tanh()),
            ("powf(x,0.5)", x.powf(0.5)),
            ("powi(x,-2)", x.powi(-2)),
            ("powu(x,2)", x.powu(2)),
            ("scale(x,2)", x * 2.0),
            ("unscale(x,2)", x / 2.0),
            ("fdiv(x,1+i)", x / C::new(1.0, 1.0)),
            ("floor(1.25-2.5i)", C::new(1.0, -3.0)),
            ("ceil(1.25-2.5i)", C::new(2.0, -2.0)),
            ("round(1.25-2.5i)", C::new(1.0, -3.0)),
            ("trunc(1.25-2.5i)", C::new(1.0, -2.0)),
            ("minabs(3,1+i)", C::new(1.0, 1.0)),
            ("maxabs(3,1+i)", C::new(3.0, 0.0)),
            ("avg(3,1+i)", C::new(2.0, 0.5)),
        ] {
            assert_close(eval(source, x), expected);
        }
    }

    #[test]
    fn nonfinite_predicates_can_inspect_intermediate_values() {
        for (names, arg) in [
            (&["is_nan", "isnan"][..], "0/0"),
            (&["is_infinite", "isinf", "isinfinite"][..], "inf"),
            (&["is_finite", "isfinite"][..], "x"),
            (&["is_normal", "isnormal"][..], "1+i"),
        ] {
            for name in names {
                assert_close(
                    eval(&format!("{name}({arg})"), C::new(1.0, 2.0)),
                    C::new(1.0, 0.0),
                );
            }
        }
        assert_close(eval("isfinite(1/0)", C::new(0.0, 0.0)), C::new(0.0, 0.0));
        assert_close(eval("isnan(nan)", C::new(0.0, 0.0)), C::new(1.0, 0.0));
    }

    #[test]
    fn gamma_supports_reflection_and_complex_arguments() {
        let x = C::new(0.0, 0.0);
        assert_close(
            eval("gamma(0.5)", x),
            C::new(std::f64::consts::PI.sqrt(), 0.0),
        );
        assert_close(
            eval("gamma(-0.5)", x),
            C::new(-2.0 * std::f64::consts::PI.sqrt(), 0.0),
        );
        let expected = std::f64::consts::PI / std::f64::consts::PI.sinh();
        assert!((eval("gamma(i)", x).norm_sqr() - expected).abs() < 1e-10);
    }

    #[test]
    fn tetration_has_higher_precedence_than_power_and_associates_right() {
        for (source, expected, arguments) in [
            ("2^^3^2", 25.0, vec![(2.0, 3.0)]),
            ("2^3^^2", 32.0, vec![(3.0, 2.0)]),
            ("2^^3^^2", 7.0, vec![(3.0, 2.0), (2.0, 5.0)]),
            ("-2^^2", -4.0, vec![(2.0, 2.0)]),
            ("(-2)^^2", 0.0, vec![(-2.0, 2.0)]),
            ("2^^-3", -1.0, vec![(2.0, -3.0)]),
            ("(2^3)^^2", 10.0, vec![(8.0, 2.0)]),
        ] {
            let mut calls = Vec::new();
            let value = Expression::parse(source)
                .unwrap()
                .evaluate(C::new(0.0, 0.0), &mut |_, a, b| {
                    calls.push((a, b));
                    Ok::<_, ()>(a + b)
                })
                .unwrap();
            assert_close(value, C::new(expected, 0.0));
            assert_eq!(calls.len(), arguments.len(), "{source}");
            for ((a, b), (expected_a, expected_b)) in calls.into_iter().zip(arguments) {
                assert_close(a, C::new(expected_a, 0.0));
                assert_close(b, C::new(expected_b, 0.0));
            }
        }
    }

    #[test]
    fn requested_expression_passes_both_complex_operands_to_tet_once() {
        let x = C::new(1.3, -0.2);
        let tet_value = C::new(4.0, 5.0);
        let mut calls = Vec::new();
        let value = Expression::parse("x^^x-x^x+x")
            .unwrap()
            .evaluate(x, &mut |_, a, b| {
                calls.push((a, b));
                Ok::<_, ()>(tet_value)
            })
            .unwrap();
        assert_close(value, tet_value - x.powc(x) + x);
        assert_eq!(calls, [(x, x)]);
    }

    #[test]
    fn nested_tetration_and_functions_preserve_errors_without_retries() {
        let expression = Expression::parse("sin((x+1)^^(x-i)) + x^^2").unwrap();
        assert!(expression.uses_tet());
        assert!(!Expression::parse("sin(x)^2+x").unwrap().uses_tet());
        let mut calls = Vec::new();
        let result = expression.evaluate(C::new(2.0, 3.0), &mut |_, a, b| {
            calls.push((a, b));
            Err::<C, _>("solver failed")
        });
        assert_eq!(result, Err("solver failed"));
        assert_eq!(calls, [(C::new(3.0, 3.0), C::new(2.0, 2.0))]);
    }

    #[test]
    fn inverse_tetration_functions_pass_their_operands_to_tet_in_order() {
        let x = C::new(1.3, -0.2);
        let (tet, slog, ssrt) = (C::new(4.0, 5.0), C::new(6.0, 7.0), C::new(8.0, 9.0));
        let run = |source: &str| {
            let mut calls = Vec::new();
            let value = Expression::parse(source)
                .unwrap()
                .evaluate(x, &mut |operation, a, b| {
                    calls.push((operation, a, b));
                    Ok::<_, ()>(match operation {
                        Operation::Tetration => tet,
                        Operation::SuperLog => slog,
                        Operation::SuperRoot => ssrt,
                        _ => unreachable!("these expressions have no pentation"),
                    })
                })
                .unwrap();
            (value, calls)
        };
        let (value, calls) = run("x^^x + ate(2+i, x) - ssrt(x, 1.5-i)");
        assert_close(value, tet + slog - ssrt);
        assert_eq!(
            calls,
            [
                (Operation::Tetration, x, x),
                (Operation::SuperLog, C::new(2.0, 1.0), x),
                (Operation::SuperRoot, x, C::new(1.5, -1.0)),
            ]
        );
        let (value, calls) = run("2SLOG(x, sroot(3, x)^^i)");
        assert_close(value, 2.0 * slog);
        assert_eq!(
            calls,
            [
                (Operation::SuperRoot, C::new(3.0, 0.0), x),
                (Operation::Tetration, ssrt, C::new(0.0, 1.0)),
                (Operation::SuperLog, x, tet),
            ]
        );
    }

    #[test]
    fn tet_function_is_the_tetration_operator() {
        let x = C::new(1.3, -0.2);
        let run = |source: &str| {
            let mut calls = Vec::new();
            let value = Expression::parse(source)
                .unwrap()
                .evaluate(x, &mut |operation, a, b| {
                    calls.push((operation, a, b));
                    Ok::<_, ()>(a + 2.0 * b)
                })
                .unwrap();
            (value, calls)
        };
        assert_eq!(run("tet(2+i, x)"), run("(2+i)^^x"));
        let (value, calls) = run("3TET(x, tet(2, i))");
        let inner = C::new(2.0, 2.0);
        assert_close(value, 3.0 * (x + 2.0 * inner));
        assert_eq!(
            calls,
            [
                (Operation::Tetration, C::new(2.0, 0.0), C::new(0.0, 1.0)),
                (Operation::Tetration, x, inner),
            ]
        );
        assert!(Expression::parse("tet(2, x)").unwrap().uses_tet());
        for source in ["tet(x)", "tet(x, 2, 3)", "tet", "tet x, 2"] {
            let error = Expression::parse(source).unwrap_err();
            assert!(error.contains("byte"), "{source}: {error}");
        }
    }

    #[test]
    fn inverse_tetration_functions_need_tet_two_arguments_and_preserve_errors() {
        for source in ["slog(2, x)", "ate(2, x)", "ssrt(x, 2)", "sin(sroot(x, 2))"] {
            assert!(Expression::parse(source).unwrap().uses_tet(), "{source}");
        }
        for source in ["slog(x)", "ate()", "ssrt(x, 2, 3)", "sroot", "sroot x, 2"] {
            let error = Expression::parse(source).unwrap_err();
            assert!(error.contains("byte"), "{source}: {error}");
        }
        let mut calls = Vec::new();
        let result = Expression::parse("ate(ssrt(x, 2), x) + x^^2")
            .unwrap()
            .evaluate(C::new(2.0, 3.0), &mut |operation, _, _| {
                calls.push(operation);
                Err::<C, _>("solver failed")
            });
        assert_eq!(result, Err("solver failed"));
        assert_eq!(calls, [Operation::SuperRoot]);
    }

    #[test]
    fn pentation_binds_tighter_than_tetration_and_associates_right() {
        // The stand-in adds its operands, and tells a pentation by one more.
        for (source, expected, calls_expected) in [
            ("2^^^3", 6.0, vec![(Operation::Pentation, 2.0, 3.0)]),
            ("pen(2, 3)", 6.0, vec![(Operation::Pentation, 2.0, 3.0)]),
            ("PEN(2, 3)", 6.0, vec![(Operation::Pentation, 2.0, 3.0)]),
            (
                "2^^3^^^2",
                8.0,
                vec![
                    (Operation::Pentation, 3.0, 2.0),
                    (Operation::Tetration, 2.0, 6.0),
                ],
            ),
            (
                "2^^^3^^2",
                8.0,
                vec![
                    (Operation::Pentation, 2.0, 3.0),
                    (Operation::Tetration, 6.0, 2.0),
                ],
            ),
            (
                "2^^^3^^^2",
                9.0,
                vec![
                    (Operation::Pentation, 3.0, 2.0),
                    (Operation::Pentation, 2.0, 6.0),
                ],
            ),
            ("2^^^3^2", 36.0, vec![(Operation::Pentation, 2.0, 3.0)]),
            ("2^3^^^2", 64.0, vec![(Operation::Pentation, 3.0, 2.0)]),
            ("-2^^^2", -5.0, vec![(Operation::Pentation, 2.0, 2.0)]),
            ("2^^^-3", 0.0, vec![(Operation::Pentation, 2.0, -3.0)]),
            ("2*3^^^2", 12.0, vec![(Operation::Pentation, 3.0, 2.0)]),
            ("2 3^^^2", 12.0, vec![(Operation::Pentation, 3.0, 2.0)]),
        ] {
            let mut calls = Vec::new();
            let value = Expression::parse(source)
                .unwrap()
                .evaluate(C::new(0.0, 0.0), &mut |operation, a, b| {
                    calls.push((operation, a, b));
                    let more = f64::from(u8::from(operation == Operation::Pentation));
                    Ok::<_, ()>(a + b + more)
                })
                .unwrap();
            assert_close(value, C::new(expected, 0.0));
            assert_eq!(calls.len(), calls_expected.len(), "{source}");
            for ((operation, a, b), (expected_operation, expected_a, expected_b)) in
                calls.into_iter().zip(calls_expected)
            {
                assert_eq!(operation, expected_operation, "{source}");
                assert_close(a, C::new(expected_a, 0.0));
                assert_close(b, C::new(expected_b, 0.0));
            }
        }
    }

    #[test]
    fn pentation_functions_pass_their_operands_to_tet_in_order_and_preserve_errors() {
        let x = C::new(1.3, -0.2);
        let (pen, plog, proot) = (C::new(4.0, 5.0), C::new(6.0, 7.0), C::new(8.0, 9.0));
        let run = |source: &str| {
            let mut calls = Vec::new();
            let value = Expression::parse(source)
                .unwrap()
                .evaluate(x, &mut |operation, a, b| {
                    calls.push((operation, a, b));
                    Ok::<_, ()>(match operation {
                        Operation::Pentation => pen,
                        Operation::PentaLog => plog,
                        Operation::PentaRoot => proot,
                        _ => C::new(0.0, 0.0),
                    })
                })
                .unwrap();
            (value, calls)
        };
        let (value, calls) = run("x^^^x + plog(2+i, x) - proot(x, 1.5-i)");
        assert_close(value, pen + plog - proot);
        assert_eq!(
            calls,
            [
                (Operation::Pentation, x, x),
                (Operation::PentaLog, C::new(2.0, 1.0), x),
                (Operation::PentaRoot, x, C::new(1.5, -1.0)),
            ]
        );
        let (value, calls) = run("2PLOG(x, proot(3, x)^^^i)");
        assert_close(value, 2.0 * plog);
        assert_eq!(
            calls,
            [
                (Operation::PentaRoot, C::new(3.0, 0.0), x),
                (Operation::Pentation, proot, C::new(0.0, 1.0)),
                (Operation::PentaLog, x, pen),
            ]
        );
        for source in ["2^^^x", "pen(2, x)", "plog(2, x)", "sin(proot(x, 2))"] {
            assert!(Expression::parse(source).unwrap().uses_tet(), "{source}");
        }
        for source in ["pen(x)", "plog()", "proot(x, 2, 3)", "proot", "pen x, 2"] {
            let error = Expression::parse(source).unwrap_err();
            assert!(error.contains("byte"), "{source}: {error}");
        }
        let mut calls = Vec::new();
        let result = Expression::parse("plog(proot(x, 2), x) + x^^^2")
            .unwrap()
            .evaluate(C::new(2.0, 3.0), &mut |operation, _, _| {
                calls.push(operation);
                Err::<C, _>("solver failed")
            });
        assert_eq!(result, Err("solver failed"));
        assert_eq!(calls, [Operation::PentaRoot]);
    }

    #[test]
    fn zeration_is_the_successor_of_its_second_operand_and_binds_least() {
        let x = C::new(0.7, 0.3);
        for (source, expected) in [
            ("2\u{2218}3", C::new(4.0, 0.0)),
            ("zer(2, 3)", C::new(4.0, 0.0)),
            ("hyp0(i, 3)", C::new(4.0, 0.0)),
            ("ZER(7, x)", x + 1.0),
            ("zer(2+3i, 4-5i)", C::new(5.0, -5.0)),
            ("zlog(2, 4)", C::new(3.0, 0.0)),
            ("zlog(x, x\u{2218}x)", x),
            ("x\u{2218}zlog(i, x)", x),
            // The sign binds less than a sum and groups from the left.
            ("1\u{2218}2+3", C::new(6.0, 0.0)),
            ("(1\u{2218}2)+3", C::new(6.0, 0.0)),
            ("1\u{2218}2\u{2218}3", C::new(4.0, 0.0)),
            ("2*3\u{2218}4*5", C::new(21.0, 0.0)),
            ("-1\u{2218}2", C::new(3.0, 0.0)),
            ("2\u{2218}-3", C::new(-2.0, 0.0)),
            ("2 \u{2218} 3", C::new(4.0, 0.0)),
            ("sin(0\u{2218}x)^2 + cos(0\u{2218}x)^2", C::new(1.0, 0.0)),
            // The recurrence that makes it the rank below addition.
            ("3 + (4 + 1) - (3\u{2218}(3 + 4))", C::new(0.0, 0.0)),
            // The first operand may be any number, an infinite one too.
            ("zer(inf, 2)", C::new(3.0, 0.0)),
            ("zer(1/x, 2)", C::new(3.0, 0.0)),
        ] {
            assert_close(eval(source, x), expected);
        }
        // What has no value is no operand, as in tet.
        for source in ["zer(0/0, 2)", "zlog(nan, 2)", "nan\u{2218}2", "zer(2, nan)"] {
            assert!(eval(source, x).is_nan(), "{source}");
        }
        // It runs nothing, and its first operand is computed.
        assert!(!Expression::parse("x\u{2218}x + lzer(x, 1, 2)")
            .unwrap()
            .uses_tet());
        assert!(Expression::parse("2^^x\u{2218}1").unwrap().uses_tet());
        assert!(Expression::parse("x\u{2218}1").unwrap().uses_variable());
        let result = Expression::parse("zer(2^^x, 1)")
            .unwrap()
            .evaluate(x, &mut |_, _, _| Err::<C, _>("solver failed"));
        assert_eq!(result, Err("solver failed"));
    }

    #[test]
    fn logarithmic_zeration_and_its_inverse_have_the_values_of_tet() {
        let x = C::new(0.7, 0.3);
        // mpmath, 60 digits: the references of the tests of tet.
        for (source, re, im) in [
            ("lzer(2, 3, e)", 3.313261687518223, 0.0),
            ("lzer(3, 5, 100)", 5.000021713638431, 0.0),
            (
                "lzer(0, i*pi/2, e)",
                0.34657359027997264,
                std::f64::consts::FRAC_PI_4,
            ),
            (
                "lzer(1+2i, 3-i, 2+i)",
                3.0315466347330824,
                -0.9568542109511806,
            ),
            ("lzer(0.3, -1.7, 0.25)", -1.7437314206251697, 0.0),
            ("lzer(1, 2, -2)", 0.04642032354540813, -0.2103936242079302),
            (
                "lzer(40+3i, 41-2i, 3)",
                41.20826443251347,
                -2.172503283111725,
            ),
            ("lzer(700i, 3, e)", 2.9577249757070226, 0.02825592455712083),
            ("lzinv(3, 4, 2)", 3.0, 4.532360141827194),
            ("lzinv(3, 2, 1/2)", 3.0, -4.532360141827194),
            ("lzinv(2, 3, 1/2)", 3.0, 0.0),
            ("lzinv(pi, e, 10)", 2.935870083499807, 0.0),
            ("lzinv(e, pi, 10)", 2.935870083499807, 1.3643763538418414),
            (
                "lzinv(1+2i, 3-i, 2+i)",
                1.2817865190791637,
                -3.9758298229781793,
            ),
            (
                "lzinv(3-i, 1+2i, 2+i)",
                2.9705070943606776,
                -1.044842080775817,
            ),
            // Powers that nearly cancel keep their digits.
            ("lzinv(2 + 1e-9, 2, e)", -18.723265753706044, 0.0),
            ("lzer(2, 2 + 1e-9, e)", 2.6931471810599454, 0.0),
        ] {
            let value = eval(source, x);
            let expected = C::new(re, im);
            assert!(
                (value - expected).norm() <= 1e-13 * expected.norm().max(1.0),
                "{source}: expected {expected}, got {value}"
            );
        }
        for (source, expected) in [
            // With the base 2 a∘a is a + 1, with sqrt(2) a + 2, with 1/2 a - 1.
            ("lzer(3, 3, 2)", C::new(4.0, 0.0)),
            ("lzer(3, 3, sqrt2)", C::new(5.0, 0.0)),
            ("lzer(3, 3, 1/2)", C::new(2.0, 0.0)),
            ("lzinv(4, 3, 2)", C::new(3.0, 0.0)),
            // Commutative, associative, and addition distributes over it.
            ("lzer(x, 2, 3) - lzer(2, x, 3)", C::new(0.0, 0.0)),
            (
                "lzer(lzer(1, x, 3), 4, 3) - lzer(1, lzer(x, 4, 3), 3)",
                C::new(0.0, 0.0),
            ),
            ("5 + lzer(1, x, 3) - lzer(6, x + 5, 3)", C::new(0.0, 0.0)),
            ("lzinv(lzer(x, 3-2i, 1.5+i), 3-2i, 1.5+i)", x),
            ("lzer(lzinv(5, x, 7), x, 7)", C::new(5.0, 0.0)),
            // Neither power is formed: none can overflow.
            ("lzer(1e300, 1e300, 2) - 1e300", C::new(0.0, 0.0)),
            ("lzer(1e30, 1, e)/1e30", C::new(1.0, 0.0)),
            ("lzer(-1e30, 1, e)", C::new(1.0, 0.0)),
        ] {
            assert_close(eval(source, x), expected);
        }
        // Real operands with a positive base stay real, a larger power taken away has pi/ln b.
        for source in [
            "lzer(2, 3, e)",
            "lzer(x - x + 2, 3, 0.5)",
            "lzinv(3, 2, 10)",
        ] {
            assert_eq!(eval(source, x).im, 0.0, "{source}");
        }
        // The logarithm of zero, and the bases 0 and 1, have no value: a gap in the plot.
        for source in [
            "lzinv(3, 3, 2)",
            "lzinv(x, x, 2)",
            "lzer(1, 2, 1)",
            "lzer(1, 2, 0)",
            "lzinv(1, 2, 1)",
        ] {
            assert!(!eval(source, x).is_finite(), "{source}");
        }
        for source in [
            "lzer(x)",
            "lzer(x, 2)",
            "lzinv(1, 2, 3, 4)",
            "lzer",
            "zer(x)",
            "zlog()",
        ] {
            let error = Expression::parse(source).unwrap_err();
            assert!(error.contains("byte"), "{source}: {error}");
        }
    }

    #[test]
    fn rejects_invalid_syntax_unknown_functions_and_wrong_arities() {
        for source in [
            "",
            "2+",
            "x^^",
            "^^x",
            "x^^^",
            "^^^x",
            "2^^^^3",
            "2^^ ^3",
            "x\u{2218}",
            "\u{2218}x",
            "2^ ^3",
            "sin()",
            "sin(x,x)",
            "sin",
            "log()",
            "log(x,2,3)",
            "pow(x)",
            "complex(x)",
            "unknownfn(x)",
            "bogus",
            "(x",
            "x)",
            "x,2",
            "sin(x,)",
            "x**2",
            "x!",
            "x[0]",
        ] {
            let error = Expression::parse(source).unwrap_err();
            assert!(error.contains("byte"), "{source}: {error}");
        }
    }
}
