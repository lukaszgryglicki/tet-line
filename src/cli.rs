use crate::expression::{Expression, Operation};
use crate::sampling::{MAX_PRECISION, PRECISION};
use num_complex::Complex64;

pub const USAGE: &str = "\
Usage: tet-line [--screenshot=FILE.png] <expression> \
<plot_from_re> <plot_from_im> <plot_to_re> <plot_to_im> [number_of_points]
       tet-line [--screenshot=FILE.png] <expression> <plot_from> <plot_to> [number_of_points]
       tet-line [--screenshot=FILE.png] --expr=EXPRESSION \
<plot_from_re> <plot_from_im> <plot_to_re> <plot_to_im> [number_of_points]
       tet-line [--screenshot=FILE.png] --expr=EXPRESSION <plot_from> <plot_to> [number_of_points]
       tet-line [--screenshot=FILE.png] <base_re> <base_im> \
<plot_from_re> <plot_from_im> <plot_to_re> <plot_to_im> [number_of_points]
       every form also takes --tet-prec N and --anim 'ANIM_FROM;ANIM_TO;FRAMES;SECONDS'
       and --yaw DEGREES --pitch DEGREES --roll DEGREES --auto-rotation[=DEGREES] --console;
       with --anim also --mp4=FILE.mp4, --lossy and --auto-scale-frames

Draw a complex function along the inclusive line from plot_from to plot_to.
The two ends of the line are four real coordinates, or two complex points:
-2 -1 2 1 and -2-i 2+i are the same line.
The number of points defaults to 512 and must be at least 2.
Line/base coordinates must be finite; negative arguments need no extra flags.
Quote expressions. x (or z) is the complex point on the argument line.
Operators: + - * / ^ ^^ ^^^ \u{2218}, parentheses and implicit multiplication (2x, 3i).
^^ is tetration and binds tighter than ^; both associate right, before unary -.
tet(b,h) is b^^h written as a function.
^^^ is pentation, b^^^(h+1) = b^^(b^^^h): it binds tighter than ^^ and associates right.
pen(b,h) is b^^^h; plog(b,z) is the height h and proot(z,h) the base b in b^^^h = z.
a\u{2218}b is zeration, b + 1 whatever a is; it binds less than + and associates left.
zer(a,b) (or hyp0) is a\u{2218}b, and zlog(a,c) = c - 1 is the b in a\u{2218}b = c.
lzer(x,y,b) = log_b(b^x + b^y) is logarithmic zeration, lzinv(x,y,b) = log_b(b^x - b^y).
Constants: i, j, pi, tau, e. Functions match rust-opengl-complex-drawer, including
sin, cos, tan, exp, ln, log, sqrt, abs, arg, re, im, conj, pow, gamma and factorial.
A zero has no sign, as in tet: sqrt(-4) is 2i and ln(-1) is pi i.
slog(b,z) (or ate) is the height h and ssrt(z,h) (or sroot) the base b in b^^h = z.
Named real constants (aliases after /): pi, e, tau, phi/golden, gamma/eulergamma
(gamma( is still the function), catalan, apery/zeta3, zeta2/basel, ln2, ln10, sqrt2,
sqrt3, sqrt5, sqrtpi, halfpi, eta/towermax = e^(1/e), towermin = e^(-e), einv,
omega, dottie, gelfond, gelfondschneider, ramanujan, silver, plastic, supergolden,
tribonacci, lemniscate, gauss, levy, khinchin, erdosborwein, cahen, recfib,
gompertz, soldner, laplace, parabolic, deg/degree, niven, twinprime, mertens.
Unicode aliases: \u{3c0}, \u{3c4}, \u{3c6}, \u{3b3}, \u{3b7}, \u{3a9}, \u{3d6} (lemniscate), \
\u{221a}2, \u{221a}3, \u{221a}5, \u{221a}\u{3c0}.
A coordinate that is not a plain number is a constant expression without x or z,
evaluated once (^^, ^^^ and the functions of tet run tet) to a finite real value: -pi 0 tau/3 0,
'pi*e^e-pow(2, 0.5)' or 1.5^^2; as base_re it needs number_of_points.
plot_from and plot_to are such expressions with a finite complex value:
'e^-e' e, -2-i 2+i or 'exp(i*pi/4)' '2^^0.5'.
Use --expr=EXPRESSION for numeric constants with a point count; six/seven
numeric positionals retain the original fixed-base tetration format.

Each ^^ or tet(b,h) runs PATH's tet at 13-digit precision; other math is local.
--tet-prec N (or --tet-prec=N) asks tet for N digits instead, from 1 to 15, in the
calculation of the samples; constant coordinates keep 13. The results are kept as f64
numbers, which hold 15 digits; fewer digits make tet faster for some bases.
slog/ssrt run tet's --slog/--sroot modes; ssrt at non-integer heights can be slow.
^^^, pen, plog and proot run its --pen/--plog/--proot modes, about a second a sample
for a real base above 1 (proot much longer). The zerations are local math.
What tet takes, in short (tet --help has it all); a sample that it has no value for is a gap:
  b^^h        every base but the neutral ones on the edge of the Shell-Thron region
              (e^-e; e^(1/e) is fine); 0 at whole heights only; every height but -2, -3, ...
  slog(b,z)   those bases without 0 and 1; a value that b^^h takes
  ssrt(z,h)   every value (0 at odd heights only); every height but 0, -1, -2, ...
  b^^^h       whole heights from -2 on: every base. Other heights: real bases above 1;
              complex bases outside the Shell-Thron region (half a minute to minutes a
              sample); negative bases but -1; real bases from 0.15 to 1; bases inside the
              region next to the real axis (1+i). Not 0, 1, -1, e^-e, i
  plog(b,z)   the bases of b^^^h at other heights; a value whose way back under slog
              reaches the fixed point of b^^z
  proot(z,h)  a real value above 1 at a real height above 0; or a value of a size above 1
              at a height with a real part above 0, one of them complex (a search: minutes
              to hours a sample); the height 1 with every value
Uses all available CPUs. Expressions without ^^, ^^^, tet, slog, ssrt, pen, plog or
proot do not need tet.
Failed/nonfinite samples leave gaps. Exploration never recalculates values.
x = position along the complex argument line, y = Re(result), z = Im(result).

--anim 'ANIM_FROM;ANIM_TO;FRAMES;SECONDS' (or --anim=...) animates the line: its start
moves from plot_from to ANIM_FROM and its end from plot_to to ANIM_TO in FRAMES equal
steps, the first and the last line included, shown in SECONDS and then again from the
start. ANIM_FROM and ANIM_TO are points like plot_from and plot_to, FRAMES is at least 2.
-2+i 6-i --anim '2+i;6+i;100;5' moves the line to 2+i 6+i in 100 frames, 20 a second.
Every frame is calculated before the window opens: FRAMES times number_of_points values.
The Re and Im axes are fitted once, to the values of all frames. --auto-scale-frames
fits them to every frame by itself instead, in the window and in the videos: each frame
is the most detailed view of its line, and the bounds of the axes change with it.

With --anim, M starts an MP4 video of the window and N ends it and saves it as
tet-line-<timestamp>.mp4. It has FRAMES / SECONDS pictures a second and each of them is
one frame later: the animation, the rotation and the keys keep the time of the video.
--mp4=FILE.mp4 saves the animation as a video instead, every frame once and seen from the
first view, which turns with --auto-rotation. No window is shown; the pictures have the
size of the screen.
ffmpeg from PATH writes the videos. Every frame is a PNG picture that comes back exactly:
ffmpeg -i FILE.mp4 frame-%04d.png. --lossy makes H.265 videos, about ten times smaller.

--yaw DEGREES, --pitch DEGREES and --roll DEGREES (or --yaw=DEGREES ...) turn the first
view, the one that 0 returns to; without them it has yaw 37.24, pitch 22.92 and roll 0.
Yaw 0 and pitch 0 look along the z axis, x to the right and y up. Yaw moves the camera
to the right around the plot and pitch lifts it, up to 87.09 as W does; roll turns the
picture counter-clockwise.
--auto-rotation starts with the rotation of R on. --auto-rotation=DEGREES gives its speed
in degrees of yaw a second, a negative one the other way; without it a window turns as
always, 14.32 degrees a second, and a video of --mp4 turns once in its whole length.

Without an X11 display (DISPLAY) the plot is the whole screen of the text console that the
program is started on, on Linux and FreeBSD: SDL2 shows it with its KMSDRM driver, and the
keys are those of the console. --console does that also when DISPLAY is set. Esc or Ctrl+C
ends the program, and on FreeBSD a switch to another console does. Where the keys come
from the terminal (always on FreeBSD) there is no mouse, and a key counts as held while it
repeats.

Mouse: left-drag orbit, right/middle-drag pan, wheel zoom.
Keys: A/D W/S Q/E rotate, Z/X zoom, R auto-rotate, 0 reset, P save PNG, F1 help, Esc quit.
Space pauses and resumes an animation; M starts an MP4 video of it and N saves it.
--screenshot=FILE.png saves the initial view and exits; of an animation that is its
first line, and only that one is calculated.
-h, --help prints this help without opening a window.

Examples: tet-line 'x^^x-x^x+x' 1 0 2 0
          tet-line 'x^^x-x^x+x' 1 2
          tet-line 'sin(x)+exp(i*x)' -2 0 2 0
          tet-line 'sin(x)+exp(i*x)' -2-i 2+i 1024
          tet-line 1.333 -0.06 -2 0 2 0
          tet-line --tet-prec 6 '2^^x' -1 3
          tet-line 'slog(2,x)' -2+i 6-i --anim '2+i;6+i;100;5'
          tet-line 'slog(2,x)' -2+i 6-i --anim '2+i;6+i;100;5' --mp4=slog.mp4 --yaw 20
          tet-line 'e^^^x' -3 1.5 64
          tet-line 'lzer(x, 1, 2) + i*(x\u{2218}x)' -4 6
          tet-line 'x^x' -3+3i 2-3i --anim '-3-3i;2+3i;512;16' --mp4=turn.mp4 --auto-rotation
          tet-line 'x^x' -3+3i 2-3i --anim '-3-3i;2+3i;512;16' --auto-scale-frames
";

/// `--anim`: where the two ends of the line arrive, in how many lines and how fast.
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    pub from: Complex64,
    pub to: Complex64,
    /// The lines that are drawn, the first and the last one included.
    pub frames: usize,
    /// The time that all the frames take.
    pub seconds: f64,
}

/// `--yaw`, `--pitch` and `--roll`: the angles of the first view in degrees. The viewer has its
/// own angle where one is missing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Angles {
    pub yaw: Option<f32>,
    pub pitch: Option<f32>,
    pub roll: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub function: Expression,
    pub from: Complex64,
    pub to: Complex64,
    pub points: usize,
    pub screenshot: Option<String>,
    pub animation: Option<Animation>,
    pub angles: Angles,
    /// `--mp4`: the animation is saved as this video and no window is shown.
    pub mp4: Option<String>,
    /// `--lossy`: videos are H.265 instead of lossless pictures.
    pub lossy: bool,
    /// `--auto-rotation`: the view turns from the start, as after `R`; the inner value is the
    /// speed in degrees a second when one is given.
    pub auto_rotation: Option<Option<f32>>,
    /// `--auto-scale-frames`: the two result axes are fitted to every frame by itself.
    pub auto_scale_frames: bool,
    /// `--tet-prec`: the significant digits that `tet` is asked for in the calculation of the
    /// samples. The constants of the command line keep 13.
    pub tet_prec: usize,
    /// `--console`: the window is the screen of the text console although a display is set.
    pub console: bool,
}

impl Config {
    pub fn parse(
        args: impl IntoIterator<Item = String>,
        tet: &mut impl FnMut(Operation, Complex64, Complex64) -> Result<Complex64, String>,
    ) -> Result<Option<Self>, String> {
        let mut positional = Vec::new();
        let mut screenshot = None;
        let mut expression = None;
        let mut animation: Option<String> = None;
        let mut angles = Angles::default();
        let mut mp4 = None;
        let mut lossy = false;
        let mut auto_rotation = None;
        let mut auto_scale_frames = false;
        let mut tet_prec = None;
        let mut console = false;
        let mut options = true;
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            if options {
                if matches!(arg.as_str(), "-h" | "--help") {
                    return Ok(None);
                }
                if arg == "--" {
                    options = false;
                    continue;
                }
                if let Some(path) = arg.strip_prefix("--screenshot=") {
                    if path.is_empty() {
                        return Err("--screenshot requires a file name".to_owned());
                    }
                    if screenshot.replace(path.to_owned()).is_some() {
                        return Err("--screenshot may only be specified once".to_owned());
                    }
                    continue;
                }
                if let Some(source) = arg.strip_prefix("--expr=") {
                    if expression.replace(source.to_owned()).is_some() {
                        return Err("--expr may only be specified once".to_owned());
                    }
                    continue;
                }
                // `--anim=VALUE`, or `--anim VALUE` with the value in the next argument.
                let value = match arg.strip_prefix("--anim=") {
                    Some(value) => Some(value.to_owned()),
                    None if arg == "--anim" => Some(args.next().ok_or(ANIMATION_FORMAT)?),
                    None => None,
                };
                if let Some(value) = value {
                    if animation.replace(value).is_some() {
                        return Err("--anim may only be specified once".to_owned());
                    }
                    continue;
                }
                // `--yaw=DEGREES`, or `--yaw DEGREES`: the next argument, also a negative one.
                let angle = [
                    ("--yaw", &mut angles.yaw),
                    ("--pitch", &mut angles.pitch),
                    ("--roll", &mut angles.roll),
                ]
                .into_iter()
                .find_map(|(name, angle)| match arg.strip_prefix(name) {
                    Some("") => Some((name, angle, None)),
                    Some(rest) => Some((name, angle, Some(rest.strip_prefix('=')?.to_owned()))),
                    None => None,
                });
                if let Some((name, angle, value)) = angle {
                    let degrees = value
                        .or_else(|| args.next())
                        .and_then(|value| value.parse::<f32>().ok())
                        .filter(|degrees| degrees.is_finite())
                        .ok_or_else(|| format!("{name} requires an angle in degrees"))?;
                    if angle.replace(degrees).is_some() {
                        return Err(format!("{name} may only be specified once"));
                    }
                    continue;
                }
                if let Some(path) = arg.strip_prefix("--mp4=") {
                    if path.is_empty() {
                        return Err("--mp4 requires a file name".to_owned());
                    }
                    if mp4.replace(path.to_owned()).is_some() {
                        return Err("--mp4 may only be specified once".to_owned());
                    }
                    continue;
                }
                if arg == "--lossy" {
                    lossy = true;
                    continue;
                }
                if arg == "--auto-scale-frames" {
                    auto_scale_frames = true;
                    continue;
                }
                if arg == "--console" {
                    console = true;
                    continue;
                }
                // `--tet-prec=DIGITS`, or `--tet-prec DIGITS` with the value in the next argument.
                let digits = match arg.strip_prefix("--tet-prec=") {
                    Some(value) => Some(value.to_owned()),
                    None if arg == "--tet-prec" => Some(args.next().unwrap_or_default()),
                    None => None,
                };
                if let Some(value) = digits {
                    let digits = value
                        .parse::<usize>()
                        .ok()
                        .filter(|digits| (1..=MAX_PRECISION).contains(digits))
                        .ok_or_else(|| {
                            format!(
                                "--tet-prec requires the digits that tet is asked for, an \
                                 integer from 1 to {MAX_PRECISION}, got '{value}'"
                            )
                        })?;
                    if tet_prec.replace(digits).is_some() {
                        return Err("--tet-prec may only be specified once".to_owned());
                    }
                    continue;
                }
                // Alone, or `--auto-rotation=DEGREES`: a next argument is not its value.
                let speed = match arg.strip_prefix("--auto-rotation") {
                    Some("") => Some(None),
                    Some(rest) => rest.strip_prefix('=').map(Some),
                    None => None,
                };
                if let Some(speed) = speed {
                    let speed = match speed {
                        Some(value) => Some(
                            value
                                .parse::<f32>()
                                .ok()
                                .filter(|speed| speed.is_finite())
                                .ok_or_else(|| {
                                    format!("--auto-rotation takes degrees a second, got '{value}'")
                                })?,
                        ),
                        None => None,
                    };
                    if auto_rotation.replace(speed).is_some() {
                        return Err("--auto-rotation may only be specified once".to_owned());
                    }
                    continue;
                }
                if arg.starts_with("--") {
                    return Err(format!("unknown option: {arg}"));
                }
            }
            positional.push(arg);
        }

        if expression.is_none()
            && ((3..=5).contains(&positional.len())
                || (positional.len() == 6 && positional[0].parse::<f64>().is_err()))
        {
            expression = Some(positional.remove(0));
        }
        let coordinate_count = match (expression.is_some(), positional.len()) {
            (true, 2 | 3) => 2,
            (true, 4 | 5) => 4,
            (false, 6 | 7) => 6,
            _ => {
                return Err(
                    "expected an expression and two complex points or four real coordinates, \
                     or six legacy coordinates, followed by an optional point count"
                        .to_owned(),
                )
            }
        };
        let mut numbers = [0.0; 6];
        if coordinate_count == 2 {
            for ((point, arg), name) in numbers[2..]
                .chunks_mut(2)
                .zip(&positional)
                .zip(["plot_from", "plot_to"])
            {
                let value = complex_point(arg, name, tet)?;
                point.copy_from_slice(&[value.re, value.im]);
            }
        } else {
            let offset = 6 - coordinate_count;
            let names = [
                "base_re",
                "base_im",
                "plot_from_re",
                "plot_from_im",
                "plot_to_re",
                "plot_to_im",
            ];
            for ((number, arg), name) in numbers[offset..]
                .iter_mut()
                .zip(&positional)
                .zip(&names[offset..])
            {
                if arg.parse::<f64>().is_err() {
                    *number = constant_expression(arg, tet).map_err(|reason| {
                        format!(
                            "{name} must be a finite number or a constant expression without \
                             variables, got '{arg}': {reason}"
                        )
                    })?;
                    continue;
                }
                *number = arg
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
                    .ok_or_else(|| format!("{name} must be a finite number, got '{arg}'"))?;
            }
        }
        let points = match positional.get(coordinate_count) {
            Some(arg) => arg
                .parse::<usize>()
                .ok()
                .filter(|&count| count >= 2)
                .ok_or_else(|| "number_of_points must be an integer of at least 2".to_owned())?,
            None => 512,
        };
        let function = match expression {
            Some(source) => {
                Expression::parse(&source).map_err(|err| format!("invalid expression: {err}"))?
            }
            None => Expression::tetration(Complex64::new(numbers[0], numbers[1])),
        };
        let animation = match animation {
            Some(value) => Some(Animation::parse(&value, tet)?),
            None => None,
        };
        if animation.is_none() && (mp4.is_some() || lossy) {
            return Err(format!(
                "{} requires --anim: a video is made of an animation",
                if mp4.is_some() { "--mp4" } else { "--lossy" }
            ));
        }
        if mp4.is_some() && screenshot.is_some() {
            return Err("--mp4 and --screenshot cannot be used together".to_owned());
        }
        if animation.is_none() && auto_scale_frames {
            return Err(
                "--auto-scale-frames requires --anim: it fits the axes to every frame of an \
                 animation"
                    .to_owned(),
            );
        }
        Ok(Some(Self {
            function,
            from: Complex64::new(numbers[2], numbers[3]),
            to: Complex64::new(numbers[4], numbers[5]),
            points,
            screenshot,
            animation,
            angles,
            mp4,
            lossy,
            auto_rotation,
            auto_scale_frames,
            tet_prec: tet_prec.unwrap_or(PRECISION),
            console,
        }))
    }

    /// A sample of the line of the arguments.
    #[cfg(test)]
    pub fn height(&self, index: usize) -> Complex64 {
        self.frame_height(0, index)
    }

    /// The precision of `tet` in words: "13 digits".
    pub fn tet_digits(&self) -> String {
        let plural = if self.tet_prec == 1 { "" } else { "s" };
        format!("{} digit{plural}", self.tet_prec)
    }

    /// The number of lines: the frames of an animation, otherwise one.
    pub fn frames(&self) -> usize {
        self.animation
            .as_ref()
            .map_or(1, |animation| animation.frames)
    }

    /// The two ends of the line of a frame: the first frame is the line of the arguments, the
    /// last one that of `--anim`.
    pub fn line(&self, frame: usize) -> (Complex64, Complex64) {
        match &self.animation {
            Some(animation) if frame > 0 => {
                let t = frame as f64 / (animation.frames - 1) as f64;
                (
                    between(self.from, animation.from, t),
                    between(self.to, animation.to, t),
                )
            }
            _ => (self.from, self.to),
        }
    }

    pub fn frame_height_at(&self, frame: usize, t: f64) -> Complex64 {
        let (from, to) = self.line(frame);
        between(from, to, t)
    }

    pub fn frame_height(&self, frame: usize, index: usize) -> Complex64 {
        self.frame_height_at(frame, index as f64 / (self.points - 1) as f64)
    }
}

const ANIMATION_FORMAT: &str = "--anim requires 'ANIM_FROM;ANIM_TO;FRAMES;SECONDS'";

impl Animation {
    /// The frames in a second, as the quotient that `ffmpeg` reads.
    pub fn rate(&self) -> String {
        format!("{}/{}", self.frames, self.seconds)
    }

    fn parse(
        value: &str,
        tet: &mut impl FnMut(Operation, Complex64, Complex64) -> Result<Complex64, String>,
    ) -> Result<Self, String> {
        let parts: Vec<&str> = value.split(';').map(str::trim).collect();
        let &[from, to, frames, seconds] = parts.as_slice() else {
            return Err(format!("{ANIMATION_FORMAT}, got '{value}'"));
        };
        let from = complex_point(from, "ANIM_FROM", tet)?;
        let to = complex_point(to, "ANIM_TO", tet)?;
        let frames = frames
            .parse::<usize>()
            .ok()
            .filter(|&count| count >= 2)
            .ok_or_else(|| {
                format!("FRAMES of --anim must be an integer of at least 2, got '{frames}'")
            })?;
        let seconds = seconds
            .parse::<f64>()
            .ok()
            .filter(|&time| time.is_finite() && time > 0.0)
            .ok_or_else(|| {
                format!("SECONDS of --anim must be a positive number, got '{seconds}'")
            })?;
        Ok(Self {
            from,
            to,
            frames,
            seconds,
        })
    }
}

/// A point of the complex plane given as one argument: a plain number, or a constant expression.
fn complex_point(
    arg: &str,
    name: &str,
    tet: &mut impl FnMut(Operation, Complex64, Complex64) -> Result<Complex64, String>,
) -> Result<Complex64, String> {
    let value = match arg.parse::<f64>() {
        Ok(value) => Complex64::new(value, 0.0),
        Err(_) => constant_value(arg, tet).map_err(|reason| {
            format!(
                "{name} must be a finite complex number or a constant expression \
                 without variables, got '{arg}': {reason}"
            )
        })?,
    };
    if !value.is_finite() {
        return Err(format!(
            "{name} must be a finite complex number, got '{arg}' = {value}"
        ));
    }
    Ok(value)
}

fn between(from: Complex64, to: Complex64, t: f64) -> Complex64 {
    Complex64::new(
        interpolate(from.re, to.re, t),
        interpolate(from.im, to.im, t),
    )
}

fn constant_value(
    source: &str,
    tet: &mut impl FnMut(Operation, Complex64, Complex64) -> Result<Complex64, String>,
) -> Result<Complex64, String> {
    let expression = Expression::parse(source)?;
    if expression.uses_variable() {
        return Err("it contains a variable".to_owned());
    }
    expression.evaluate(Complex64::new(0.0, 0.0), tet)
}

fn constant_expression(
    source: &str,
    tet: &mut impl FnMut(Operation, Complex64, Complex64) -> Result<Complex64, String>,
) -> Result<f64, String> {
    let value = constant_value(source, tet)?;
    if value.is_finite() && value.im.abs() <= 1e-12 * value.re.abs().max(1.0) {
        Ok(value.re)
    } else {
        Err(format!("its value {value} is not a finite real number"))
    }
}

pub fn interpolate(from: f64, to: f64, t: f64) -> f64 {
    if t == 0.0 {
        from
    } else if t == 1.0 {
        to
    } else {
        let span = to - from;
        if span.is_finite() {
            from + span * t
        } else {
            // Opposite-sign extreme endpoints can overflow in to - from.
            from * (1.0 - t) + to * t
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Option<Config>, String> {
        Config::parse(args.iter().map(|arg| arg.to_string()), &mut |_, _, _| {
            Err("unexpected tet".to_owned())
        })
    }

    #[test]
    fn accepts_negative_arguments_and_defaults_to_512_inclusive_samples() {
        let config = parse(&["1.333", "-0.06", "-2", "0", "2", "0"])
            .unwrap()
            .unwrap();
        let mut operands = None;
        config
            .function
            .evaluate(config.height(0), &mut |_, base, height| {
                operands = Some((base, height));
                Ok::<_, ()>(height)
            })
            .unwrap();
        assert_eq!(operands, Some((Complex64::new(1.333, -0.06), config.from)));
        assert_eq!(config.points, 512);
        assert_eq!(config.height(0), config.from);
        assert_eq!(config.height(511), config.to);
    }

    #[test]
    fn interpolates_imaginary_diagonal_reversed_and_degenerate_lines() {
        for (from, to, middle) in [
            ((0.0, -3.0), (0.0, 3.0), (0.0, 0.0)),
            ((-2.0, 1.0), (4.0, -3.0), (1.0, -1.0)),
            ((4.0, -3.0), (-2.0, 1.0), (1.0, -1.0)),
            ((2.0, 3.0), (2.0, 3.0), (2.0, 3.0)),
        ] {
            let config = Config {
                function: Expression::tetration(Complex64::new(2.0, 0.0)),
                from: Complex64::new(from.0, from.1),
                to: Complex64::new(to.0, to.1),
                points: 3,
                screenshot: None,
                animation: None,
                angles: Angles::default(),
                mp4: None,
                lossy: false,
                auto_rotation: None,
                auto_scale_frames: false,
                tet_prec: PRECISION,
                console: false,
            };
            assert_eq!(config.height(0), config.from);
            assert_eq!(config.height(1), Complex64::new(middle.0, middle.1));
            assert_eq!(config.height(2), config.to);
        }
        assert_eq!(interpolate(-f64::MAX, f64::MAX, 0.5), 0.0);
        assert!(interpolate(f64::MAX / 2.0, f64::MAX, 0.5).is_finite());
    }

    #[test]
    fn preserves_integer_grid_heights_without_snapping_nearby_fractional_inputs() {
        let config = parse(&["2", "0", "-2", "0", "3", "0", "6"])
            .unwrap()
            .unwrap();
        let heights: Vec<_> = (0..config.points)
            .map(|index| config.height(index))
            .collect();
        let expected: Vec<_> = (-2..=3)
            .map(|height| Complex64::new(f64::from(height), 0.0))
            .collect();
        assert_eq!(heights, expected);
        assert!(interpolate(1.0 - 1e-12, 1.0 - 2e-12, 0.5) < 1.0);
    }

    #[test]
    fn rejects_invalid_numbers_counts_and_options() {
        for bad in ["NaN", "inf", "-inf", "1e999", "not-a-number"] {
            for index in 0..6 {
                let mut args = ["2", "0", "-2", "0", "2", "0"];
                args[index] = bad;
                assert!(parse(&args).is_err(), "{args:?}");
            }
        }
        for count in ["0", "1", "-2", "2.5", "18446744073709551616"] {
            assert!(parse(&["2", "0", "-2", "0", "2", "0", count]).is_err());
        }
        assert!(parse(&[]).is_err());
        assert!(parse(&["2", "0", "-2", "0", "2", "0", "3", "4"]).is_err());
        assert!(parse(&["--unknown"]).is_err());
        assert!(parse(&["--screenshot="]).is_err());
        assert!(parse(&["--screenshot=a.png", "--screenshot=b.png"]).is_err());
    }

    #[test]
    fn accepts_help_and_screenshot_without_changing_positionals() {
        assert!(parse(&["--help"]).unwrap().is_none());
        let config = parse(&["2", "0", "--screenshot=a.png", "0", "-3", "0", "3", "17"])
            .unwrap()
            .unwrap();
        assert_eq!(config.points, 17);
        assert_eq!(config.screenshot.as_deref(), Some("a.png"));
        let config = parse(&[
            "--screenshot=--screenshot=a.png",
            "2",
            "0",
            "0",
            "0",
            "1",
            "0",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(config.screenshot.as_deref(), Some("--screenshot=a.png"));
    }

    #[test]
    fn accepts_expressions_with_default_or_explicit_sample_counts() {
        for args in [
            vec!["x^^x-x^x+x", "-2", "-1", "2", "1"],
            vec!["--expr=x^^x-x^x+x", "-2", "-1", "2", "1"],
        ] {
            let config = parse(&args).unwrap().unwrap();
            assert_eq!(config.function.source(), "x^^x-x^x+x");
            assert_eq!(config.points, 512);
            assert_eq!(config.height(0), Complex64::new(-2.0, -1.0));
            assert_eq!(config.height(511), Complex64::new(2.0, 1.0));
        }
        let config = parse(&[
            "sin(x)+3i",
            "-2",
            "-1",
            "--screenshot=expression.png",
            "2",
            "1",
            "3",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(config.points, 3);
        assert_eq!(config.height(1), Complex64::new(0.0, 0.0));
        assert_eq!(config.screenshot.as_deref(), Some("expression.png"));
        let value = config
            .function
            .evaluate(config.height(1), &mut |_, _, _| Err("unexpected tet"))
            .unwrap();
        assert_eq!(value, Complex64::new(0.0, 3.0));
    }

    #[test]
    fn disambiguates_numeric_constants_and_accepts_leading_minus_expressions() {
        for args in [
            vec!["2", "-1", "0", "1", "0"],
            vec!["--expr=2", "-1", "0", "1", "0", "9"],
        ] {
            let config = parse(&args).unwrap().unwrap();
            let value = config
                .function
                .evaluate(config.from, &mut |_, _, _| Err("unexpected tet"))
                .unwrap();
            assert_eq!(value, Complex64::new(2.0, 0.0));
            assert_eq!(config.points, if args.len() == 5 { 512 } else { 9 });
        }
        let legacy = parse(&["2", "0", "-1", "0", "1", "0"]).unwrap().unwrap();
        assert!(legacy.function.uses_tet());
        assert_eq!(legacy.points, 512);
        for (source, expected) in [("-x^2", -4.0), ("--x", 2.0)] {
            let config = parse(&["--", source, "-2", "0", "2", "0", "3"])
                .unwrap()
                .unwrap();
            let value = config
                .function
                .evaluate(config.to, &mut |_, _, _| Err("unexpected tet"))
                .unwrap();
            assert!((value - Complex64::new(expected, 0.0)).norm() < 1e-12);
        }
    }

    #[test]
    fn validates_expression_syntax_coordinates_counts_and_duplicate_options() {
        for source in ["", "x^^", "unknown(x)", "pow(x)", "sin(x,2)"] {
            assert!(parse(&[source, "0", "0", "1", "0"]).is_err());
        }
        for index in 1..=4 {
            let mut args = ["x", "0", "0", "1", "0"];
            args[index] = "NaN";
            assert!(parse(&args).is_err());
        }
        for count in ["0", "1", "-2", "2.5"] {
            assert!(parse(&["x", "0", "0", "1", "0", count]).is_err());
        }
        assert!(parse(&["--expr=x", "--expr=x", "0", "0", "1", "0"]).is_err());
        assert!(parse(&["--expr=", "0", "0", "1", "0"]).is_err());
        assert!(parse(&["x", "0", "0", "1"]).is_err());
    }

    #[test]
    fn coordinates_accept_constant_expressions_and_plain_numbers_parse_as_before() {
        let config = parse(&["x", "-2.5", "-pi", "pi*e^e-pow(2, 0.5)", "sqrt(2)+ETA", "3"])
            .unwrap()
            .unwrap();
        assert_eq!(config.from, Complex64::new(-2.5, -std::f64::consts::PI));
        assert!((config.to.re - 46.19430536603135).abs() < 1e-12);
        assert!((config.to.im - (std::f64::consts::SQRT_2 + 1.444667861009766)).abs() < 1e-12);
        assert_eq!(config.points, 3);
        let config = parse(&["--expr=x", "exp(i*pi)", "1e-3", "tau/3", "-2*e"])
            .unwrap()
            .unwrap();
        assert_eq!(config.from, Complex64::new(-1.0, 0.001));
        assert!((config.to.re - std::f64::consts::TAU / 3.0).abs() < 1e-12);
        assert_eq!(config.to.im, -2.0 * std::f64::consts::E);
        let config = parse(&["x", "1+1e-13i", "1e6+1e-7i", "1", "0"])
            .unwrap()
            .unwrap();
        assert_eq!(config.from, Complex64::new(1.0, 1e6));
        for bad in ["inf", "-Infinity", "nan", "1e999"] {
            assert_eq!(
                parse(&["x", "0", "0", bad, "0"]).unwrap_err(),
                format!("plot_to_re must be a finite number, got '{bad}'")
            );
        }
        assert_eq!(
            parse(&["x", "0", "0", "1", "0", "pi"]).unwrap_err(),
            "number_of_points must be an integer of at least 2"
        );
    }

    #[test]
    fn coordinates_reject_variables_nonreal_values_and_failed_evaluations() {
        for (coordinate, reason) in [
            ("x+1", "it contains a variable"),
            ("2sin(Z)", "it contains a variable"),
            ("sqrt(-4)", "its value 0+2i is not a finite real number"),
            ("1+1e-11i", "is not a finite real number"),
            ("2*inf", "is not a finite real number"),
            ("(pi", "expected `)` at byte 3"),
            ("towermax2", "unknown identifier `towermax2` at byte 0"),
            ("2^^3", "unexpected tet"),
        ] {
            let error = parse(&["x", "0", coordinate, "1", "0"]).unwrap_err();
            let start = format!(
                "plot_from_im must be a finite number or a constant expression without \
                 variables, got '{coordinate}': "
            );
            assert!(
                error.starts_with(&start) && error.ends_with(reason),
                "{error}"
            );
        }
    }

    #[test]
    fn two_complex_points_are_the_ends_of_the_line() {
        let ends = |args: &[&str]| {
            let config = parse(args).unwrap().unwrap();
            (config.from, config.to, config.points)
        };
        let line = (Complex64::new(-2.0, -1.0), Complex64::new(2.0, 1.0));
        assert_eq!(ends(&["x", "-2", "-1", "2", "1"]), (line.0, line.1, 512));
        for (args, points) in [
            (&["x", "-2-i", "2+i"][..], 512),
            (&["x", "-2-i", "2+i", "3"][..], 3),
            (&["--expr=x", "-2-i", "2+i"][..], 512),
            (&["--expr=x", "-i-2", "2+1i", "9"][..], 9),
            (&["x", "conj(i-2)", "abs(2)+sqrt(-4)/2"][..], 512),
        ] {
            assert_eq!(ends(args), (line.0, line.1, points), "{args:?}");
        }
        let real = |re| Complex64::new(re, 0.0);
        assert_eq!(ends(&["x", "1", "2.5"]), (real(1.0), real(2.5), 512));
        assert_eq!(
            ends(&["x", "-1e-3", "+.5", "7"]),
            (real(-0.001), real(0.5), 7)
        );
        let (from, to, _) = ends(&["x", "exp(i*pi/2)", "towermin - pi*i"]);
        assert!((from - Complex64::new(0.0, 1.0)).norm() < 1e-15);
        let pi = std::f64::consts::PI;
        assert_eq!(to, Complex64::new(0.06598803584531254, -pi));
        // A number in front of two points is the expression, not a legacy base.
        let config = parse(&["2", "0", "1"]).unwrap().unwrap();
        assert!(!config.function.uses_tet());
        assert_eq!((config.from, config.to), (real(0.0), real(1.0)));
    }

    #[test]
    fn complex_points_reject_variables_nonfinite_values_and_wrong_counts() {
        for (point, reason) in [
            ("x+1", "it contains a variable"),
            ("(pi", "expected `)` at byte 3"),
            ("2^^3", "unexpected tet"),
        ] {
            let error = parse(&["x", "0", point]).unwrap_err();
            let start = format!(
                "plot_to must be a finite complex number or a constant expression without \
                 variables, got '{point}': "
            );
            assert!(
                error.starts_with(&start) && error.ends_with(reason),
                "{error}"
            );
        }
        for (point, value) in [("inf", "inf+0i"), ("1e999", "inf+0i"), ("1/0", "NaN+NaNi")] {
            assert_eq!(
                parse(&["--expr=x", point, "1"]).unwrap_err(),
                format!("plot_from must be a finite complex number, got '{point}' = {value}")
            );
        }
        for args in [
            &["x", "0"][..],
            &["--expr=x", "0"][..],
            &["--expr=x"][..],
            &["x"][..],
        ] {
            let error = parse(args).unwrap_err();
            assert!(error.starts_with("expected an expression and two complex points"));
        }
        for count in ["1", "2.5", "x", "2+i"] {
            assert_eq!(
                parse(&["x", "0", "1", count]).unwrap_err(),
                "number_of_points must be an integer of at least 2"
            );
        }
    }

    #[test]
    fn anim_moves_both_ends_of_the_line_in_frames() {
        let point = Complex64::new;
        for args in [
            &["slog(2,x)", "-2+i", "6-i", "--anim", "2+i;6+i;100;5"][..],
            &["--anim=2+i;6+i;100;5", "slog(2,x)", "-2+i", "6-i"][..],
            &[
                "slog(2,x)",
                "--anim",
                " 2+i ; 6+i ; 100 ; 5.0 ",
                "-2",
                "1",
                "6",
                "-1",
            ][..],
        ] {
            let config = parse(args).unwrap().unwrap();
            assert_eq!(
                config.animation,
                Some(Animation {
                    from: point(2.0, 1.0),
                    to: point(6.0, 1.0),
                    frames: 100,
                    seconds: 5.0,
                }),
                "{args:?}"
            );
            assert_eq!((config.frames(), config.points), (100, 512));
            // The first frame is the line of the arguments, the last one that of --anim.
            assert_eq!(config.line(0), (point(-2.0, 1.0), point(6.0, -1.0)));
            assert_eq!(config.line(99), (point(2.0, 1.0), point(6.0, 1.0)));
            let (from, to) = config.line(33);
            assert!((from - point(-2.0 + 4.0 / 3.0, 1.0)).norm() < 1e-15);
            assert!((to - point(6.0, -1.0 + 2.0 / 3.0)).norm() < 1e-15);
            assert_eq!(config.frame_height(0, 0), config.from);
            assert_eq!(config.frame_height(0, 511), config.to);
            assert_eq!(config.frame_height(99, 0), point(2.0, 1.0));
            assert_eq!(config.frame_height(99, 511), point(6.0, 1.0));
            assert_eq!(config.frame_height_at(99, 0.5), point(4.0, 1.0));
        }
        // The legacy form and a point count take it as well.
        let config = parse(&["2", "0", "-2", "0", "2", "0", "--anim=0;4;3;1.5", "9"])
            .unwrap()
            .unwrap();
        assert!(config.function.uses_tet());
        assert_eq!((config.frames(), config.points), (3, 9));
        assert_eq!(config.line(1), (point(-1.0, 0.0), point(3.0, 0.0)));
        assert_eq!(config.animation.unwrap().seconds, 1.5);
        // Without it there is one line, whatever frame is asked for.
        let config = parse(&["x", "0", "1"]).unwrap().unwrap();
        assert_eq!((config.animation.clone(), config.frames()), (None, 1));
        assert_eq!(config.line(5), (config.from, config.to));
    }

    #[test]
    fn anim_points_are_constant_expressions_that_run_tet() {
        let mut calls = Vec::new();
        let config = Config::parse(
            ["x", "0", "1", "--anim", "2^^0.5;-e^^i;600;20"].map(str::to_owned),
            &mut |operation, a, b| {
                calls.push((operation, a, b));
                Ok(Complex64::new(1.5, 0.25))
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            config.animation,
            Some(Animation {
                from: Complex64::new(1.5, 0.25),
                to: Complex64::new(-1.5, -0.25),
                frames: 600,
                seconds: 20.0,
            })
        );
        assert_eq!(
            calls,
            [
                (
                    Operation::Tetration,
                    Complex64::new(2.0, 0.0),
                    Complex64::new(0.5, 0.0),
                ),
                (
                    Operation::Tetration,
                    Complex64::new(std::f64::consts::E, 0.0),
                    Complex64::new(0.0, 1.0),
                ),
            ]
        );
    }

    #[test]
    fn anim_rejects_wrong_fields_values_and_repetition() {
        let format = "--anim requires 'ANIM_FROM;ANIM_TO;FRAMES;SECONDS'";
        for value in ["", "2+i;6+i;100", "2+i;6+i;100;5;1", "2+i 6+i 100 5"] {
            assert_eq!(
                parse(&["x", "0", "1", "--anim", value]).unwrap_err(),
                format!("{format}, got '{value}'")
            );
        }
        for frames in ["1", "0", "-3", "2.5", "x", ""] {
            assert_eq!(
                parse(&["x", "0", "1", &format!("--anim=2+i;6+i;{frames};5")]).unwrap_err(),
                format!("FRAMES of --anim must be an integer of at least 2, got '{frames}'")
            );
        }
        for seconds in ["0", "-1", "inf", "nan", "x", ""] {
            assert_eq!(
                parse(&["x", "0", "1", &format!("--anim=2+i;6+i;2;{seconds}")]).unwrap_err(),
                format!("SECONDS of --anim must be a positive number, got '{seconds}'")
            );
        }
        for (value, name, reason) in [
            ("x;1;2;5", "ANIM_FROM", "it contains a variable"),
            ("1;(pi;2;5", "ANIM_TO", "expected `)` at byte 3"),
            ("2^^3;1;2;5", "ANIM_FROM", "unexpected tet"),
        ] {
            let error = parse(&["x", "0", "1", "--anim", value]).unwrap_err();
            assert!(
                error.starts_with(&format!("{name} must be a finite complex number or"))
                    && error.ends_with(reason),
                "{error}"
            );
        }
        assert_eq!(
            parse(&["x", "0", "1", "--anim", "1;1/0;2;5"]).unwrap_err(),
            "ANIM_TO must be a finite complex number, got '1/0' = NaN+NaNi"
        );
        assert_eq!(parse(&["x", "0", "1", "--anim"]).unwrap_err(), format);
        assert_eq!(
            parse(&["x", "0", "1", "--anim=1;2;3;4", "--anim", "1;2;3;4"]).unwrap_err(),
            "--anim may only be specified once"
        );
        // The value is the next argument whatever it looks like; after `--` it is no option.
        assert!(parse(&["x", "0", "1", "--anim", "--help"]).is_err());
        assert!(parse(&["--", "x", "0", "1", "--anim", "1;2;3;4"]).is_err());
    }

    #[test]
    fn view_angles_are_degrees_in_either_form_anywhere_among_the_arguments() {
        let config = parse(&["x", "0", "1"]).unwrap().unwrap();
        assert_eq!(config.angles, Angles::default());
        assert_eq!(config.auto_rotation, None);
        // The speed is part of the option: an argument after it is a coordinate.
        for (option, rotation) in [
            ("--auto-rotation", Some(None)),
            ("--auto-rotation=30", Some(Some(30.0))),
            ("--auto-rotation=-12.5", Some(Some(-12.5))),
        ] {
            let config = parse(&["x", option, "0", "1"]).unwrap().unwrap();
            assert_eq!(config.auto_rotation, rotation, "{option}");
            assert_eq!(
                (config.from.re, config.to.re, config.points),
                (0.0, 1.0, 512)
            );
        }
        for value in ["", "fast", "nan", "inf", "1e40"] {
            assert_eq!(
                parse(&["x", "0", "1", &format!("--auto-rotation={value}")]).unwrap_err(),
                format!("--auto-rotation takes degrees a second, got '{value}'")
            );
        }
        assert_eq!(
            parse(&["x", "0", "1", "--auto-rotation", "--auto-rotation=3"]).unwrap_err(),
            "--auto-rotation may only be specified once"
        );
        assert_eq!(
            parse(&["x", "0", "1", "--auto-rotations"]).unwrap_err(),
            "unknown option: --auto-rotations"
        );
        let config = parse(&[
            "--yaw",
            "-30",
            "x",
            "--pitch=45.5",
            "-2-i",
            "2+i",
            "--roll",
            "1e1",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(
            config.angles,
            Angles {
                yaw: Some(-30.0),
                pitch: Some(45.5),
                roll: Some(10.0),
            }
        );
        assert_eq!(
            (config.from, config.to, config.points),
            (Complex64::new(-2.0, -1.0), Complex64::new(2.0, 1.0), 512)
        );
        for (args, name) in [
            (&["--yaw"][..], "--yaw"),
            (&["--yaw="][..], "--yaw"),
            (&["--yaw", "left"][..], "--yaw"),
            (&["--pitch=nan"][..], "--pitch"),
            (&["--pitch", "inf"][..], "--pitch"),
            (&["--roll=1e40"][..], "--roll"),
            (&["--roll", "--yaw=3"][..], "--roll"),
        ] {
            let mut all = vec!["x", "0", "1"];
            all.extend(args);
            assert_eq!(
                parse(&all).unwrap_err(),
                format!("{name} requires an angle in degrees")
            );
        }
        assert_eq!(
            parse(&["x", "0", "1", "--roll=1", "--roll", "2"]).unwrap_err(),
            "--roll may only be specified once"
        );
        assert_eq!(
            parse(&["x", "0", "1", "--yawn=3"]).unwrap_err(),
            "unknown option: --yawn=3"
        );
        // After `--` it is no option.
        assert!(parse(&["--", "x", "0", "1", "--yaw", "3"]).is_err());
    }

    #[test]
    fn a_video_is_made_of_an_animation() {
        let anim = "--anim=2+i;6+i;100;2.5";
        let config = parse(&["x", "0", "1", anim]).unwrap().unwrap();
        assert_eq!((config.mp4, config.lossy), (None, false));
        assert_eq!(config.animation.unwrap().rate(), "100/2.5");
        let config = parse(&["--lossy", "x", "0", "--mp4=a b.mp4", "1", anim])
            .unwrap()
            .unwrap();
        assert_eq!(
            (config.mp4.as_deref(), config.lossy),
            (Some("a b.mp4"), true)
        );
        for (args, error) in [
            (
                &["--mp4=a.mp4"][..],
                "--mp4 requires --anim: a video is made of an animation",
            ),
            (
                &["--lossy"][..],
                "--lossy requires --anim: a video is made of an animation",
            ),
            (&[anim, "--mp4="][..], "--mp4 requires a file name"),
            (
                &[anim, "--mp4=a.mp4", "--mp4=b.mp4"][..],
                "--mp4 may only be specified once",
            ),
            (
                &[anim, "--mp4=a.mp4", "--screenshot=a.png"][..],
                "--mp4 and --screenshot cannot be used together",
            ),
            (&[anim, "--mp4", "a.mp4"][..], "unknown option: --mp4"),
        ] {
            let mut all = vec!["x", "0", "1"];
            all.extend(args);
            assert_eq!(parse(&all).unwrap_err(), error);
        }
    }

    #[test]
    fn auto_scale_frames_is_a_flag_of_an_animation() {
        let anim = "--anim=2+i;6+i;100;2.5";
        let config = parse(&["x", "0", "1", anim]).unwrap().unwrap();
        assert!(!config.auto_scale_frames);
        let config = parse(&["x", "--auto-scale-frames", "0", "1", anim])
            .unwrap()
            .unwrap();
        assert!(config.auto_scale_frames);
        assert_eq!(
            (config.from.re, config.to.re, config.points),
            (0.0, 1.0, 512)
        );
        // `--console` is a flag of every form, wherever it stands.
        assert!(!config.console);
        for args in [
            &["--console", "x", "0", "1"][..],
            &["2", "0", "0", "0", "1", "0", "--console"],
            &["x", "0", "--console", "1", anim, "--mp4=a.mp4"],
        ] {
            assert!(parse(args).unwrap().unwrap().console, "{args:?}");
        }
        assert_eq!(
            parse(&["x", "0", "1", "--auto-scale-frames"]).unwrap_err(),
            "--auto-scale-frames requires --anim: it fits the axes to every frame of an animation"
        );
        assert_eq!(
            parse(&["x", "0", "1", anim, "--auto-scale-frames=1"]).unwrap_err(),
            "unknown option: --auto-scale-frames=1"
        );
    }

    #[test]
    fn tet_prec_is_the_digits_that_the_samples_ask_tet_for() {
        let config = parse(&["x", "0", "1"]).unwrap().unwrap();
        assert_eq!(
            (config.tet_prec, config.tet_digits().as_str()),
            (13, "13 digits")
        );
        for (option, digits, words) in [
            (&["--tet-prec", "7"][..], 7, "7 digits"),
            (&["--tet-prec=15"][..], 15, "15 digits"),
            (&["--tet-prec=1"][..], 1, "1 digit"),
        ] {
            let mut args = vec!["x", "0"];
            args.extend(option);
            args.push("1");
            let config = parse(&args).unwrap().unwrap();
            assert_eq!(
                (config.tet_prec, config.tet_digits().as_str()),
                (digits, words)
            );
            assert_eq!(
                (config.from.re, config.to.re, config.points),
                (0.0, 1.0, 512)
            );
        }
        let invalid = |value: &str| {
            format!(
                "--tet-prec requires the digits that tet is asked for, an integer from 1 to 15, \
                 got '{value}'"
            )
        };
        for value in ["0", "16", "-3", "2.5", "1e1", "many", ""] {
            assert_eq!(
                parse(&["x", "0", "1", &format!("--tet-prec={value}")]).unwrap_err(),
                invalid(value)
            );
            assert_eq!(
                parse(&["x", "0", "1", "--tet-prec", value]).unwrap_err(),
                invalid(value)
            );
        }
        // The next argument is the value, whatever it looks like, and one has to follow.
        assert_eq!(
            parse(&["x", "0", "1", "--tet-prec", "--lossy"]).unwrap_err(),
            invalid("--lossy")
        );
        assert_eq!(
            parse(&["x", "0", "1", "--tet-prec"]).unwrap_err(),
            invalid("")
        );
        assert_eq!(
            parse(&["x", "0", "1", "--tet-prec=3", "--tet-prec", "3"]).unwrap_err(),
            "--tet-prec may only be specified once"
        );
        assert_eq!(
            parse(&["x", "0", "1", "--tet-precision=3"]).unwrap_err(),
            "unknown option: --tet-precision=3"
        );
    }

    #[test]
    fn coordinate_expressions_run_tet_and_keep_the_argument_forms() {
        let mut calls = Vec::new();
        let config = Config::parse(
            ["x", "1.5^^2", "0", "ate(2, 16) + 1", "0"].map(str::to_owned),
            &mut |operation, a, b| {
                calls.push((operation, a, b));
                Ok(Complex64::new(1.8371173070873836, 0.0))
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(config.from, Complex64::new(1.8371173070873836, 0.0));
        assert_eq!(config.to, Complex64::new(1.8371173070873836 + 1.0, 0.0));
        let expected = [
            (
                Operation::Tetration,
                Complex64::new(1.5, 0.0),
                Complex64::new(2.0, 0.0),
            ),
            (
                Operation::SuperLog,
                Complex64::new(2.0, 0.0),
                Complex64::new(16.0, 0.0),
            ),
        ];
        assert_eq!(calls, expected);
        calls.clear();
        let config = Config::parse(
            ["x", "1.5^^2 - i", "ate(2, 16)i + 1", "4"].map(str::to_owned),
            &mut |operation, a, b| {
                calls.push((operation, a, b));
                Ok(Complex64::new(1.8371173070873836, 0.0))
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(config.from, Complex64::new(1.8371173070873836, -1.0));
        assert_eq!(config.to, Complex64::new(1.0, 1.8371173070873836));
        assert_eq!((calls, config.points), (expected.to_vec(), 4));
        let base = |args: &[&str]| {
            let config = parse(args).unwrap().unwrap();
            let mut base = None;
            config
                .function
                .evaluate(config.from, &mut |_, a, _| {
                    base = Some(a);
                    Ok::<_, ()>(a)
                })
                .unwrap();
            (base, config.from, config.points)
        };
        let eta = 1.444667861009766;
        assert_eq!(
            base(&["2", "eta", "-pi", "0", "pi", "0"]),
            (
                Some(Complex64::new(2.0, eta)),
                Complex64::new(-std::f64::consts::PI, 0.0),
                512
            )
        );
        assert_eq!(
            base(&["eta", "0", "-2", "0", "2", "0", "5"]),
            (Some(Complex64::new(eta, 0.0)), Complex64::new(-2.0, 0.0), 5)
        );
        assert_eq!(
            base(&["eta", "0", "-2", "0", "2", "5"]),
            (None, Complex64::new(0.0, -2.0), 5)
        );
    }
}
