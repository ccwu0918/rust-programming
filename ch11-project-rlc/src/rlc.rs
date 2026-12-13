//! 串聯 RLC 電路模型（完整實作，供範例程式使用）。

use std::f64::consts::PI;
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

/// 複數。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const fn new(re: f64, im: f64) -> Self {
        Complex { re, im }
    }
    /// 大小 |z|
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    /// 相角（弧度）
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
}

impl Add for Complex {
    type Output = Complex;
    fn add(self, o: Complex) -> Complex {
        Complex::new(self.re + o.re, self.im + o.im)
    }
}

impl Sub for Complex {
    type Output = Complex;
    fn sub(self, o: Complex) -> Complex {
        Complex::new(self.re - o.re, self.im - o.im)
    }
}

impl Mul for Complex {
    type Output = Complex;
    fn mul(self, o: Complex) -> Complex {
        Complex::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}

impl Div for Complex {
    type Output = Complex;
    fn div(self, o: Complex) -> Complex {
        let d = o.re * o.re + o.im * o.im;
        Complex::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let p = f.precision().unwrap_or(3);
        write!(f, "{:.*} {:+.*}j", p, self.re, p, self.im)
    }
}

/// 串聯 RLC 電路。
#[derive(Debug, Clone, Copy)]
pub struct Circuit {
    pub r: f64,
    pub l: f64,
    pub c: f64,
}

/// 頻率掃描的一個點。
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub freq: f64,
    pub z_mag: f64,
    pub i_mag: f64,
    pub phase_deg: f64,
}

impl Circuit {
    /// 建立電路；R 不可為負，L、C 必須大於 0。
    pub fn new(r: f64, l: f64, c: f64) -> Result<Self, String> {
        if r < 0.0 {
            return Err("電阻不可為負".into());
        }
        if l <= 0.0 || c <= 0.0 {
            return Err("電感與電容必須大於 0".into());
        }
        Ok(Circuit { r, l, c })
    }

    pub fn impedance(&self, f: f64) -> Complex {
        let w = 2.0 * PI * f;
        Complex::new(self.r, w * self.l - 1.0 / (w * self.c))
    }

    pub fn resonant_freq(&self) -> f64 {
        1.0 / (2.0 * PI * (self.l * self.c).sqrt())
    }

    pub fn q_factor(&self) -> f64 {
        (self.l / self.c).sqrt() / self.r
    }

    pub fn current(&self, v: f64, f: f64) -> Complex {
        Complex::new(v, 0.0) / self.impedance(f)
    }

    /// 在 f_start~f_stop 之間以對數刻度取 n 點（n >= 2）。
    pub fn sweep(&self, v: f64, f_start: f64, f_stop: f64, n: usize) -> Vec<Point> {
        let ratio = (f_stop / f_start).powf(1.0 / (n - 1) as f64);
        (0..n)
            .map(|k| {
                let f = f_start * ratio.powi(k as i32);
                let i = self.current(v, f);
                Point {
                    freq: f,
                    z_mag: self.impedance(f).abs(),
                    i_mag: i.abs(),
                    phase_deg: i.arg().to_degrees(),
                }
            })
            .collect()
    }
}
