// 第 11 章參考解答

use crate::{Circuit, Complex, Point};
use std::f64::consts::PI;
use std::ops::{Add, Div, Mul, Sub};

impl Add for Complex {
    type Output = Complex;
    fn add(self, rhs: Complex) -> Complex {
        Complex::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl Sub for Complex {
    type Output = Complex;
    fn sub(self, rhs: Complex) -> Complex {
        Complex::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl Mul for Complex {
    type Output = Complex;
    fn mul(self, rhs: Complex) -> Complex {
        Complex::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

impl Div for Complex {
    type Output = Complex;
    fn div(self, rhs: Complex) -> Complex {
        let d = rhs.re * rhs.re + rhs.im * rhs.im;
        Complex::new(
            (self.re * rhs.re + self.im * rhs.im) / d,
            (self.im * rhs.re - self.re * rhs.im) / d,
        )
    }
}

impl Complex {
    /// 大小。
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// 相角（弧度）。
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
}

impl Circuit {
    /// 建立電路。
    pub fn new(r: f64, l: f64, c: f64) -> Result<Circuit, String> {
        if r < 0.0 {
            return Err("電阻不可為負".to_string());
        }
        if l <= 0.0 || c <= 0.0 {
            return Err("電感與電容必須大於 0".to_string());
        }
        Ok(Circuit { r, l, c })
    }

    /// 總阻抗。
    pub fn impedance(&self, f: f64) -> Complex {
        let w = 2.0 * PI * f;
        Complex::new(self.r, w * self.l - 1.0 / (w * self.c))
    }

    /// 諧振頻率。
    pub fn resonant_freq(&self) -> f64 {
        1.0 / (2.0 * PI * (self.l * self.c).sqrt())
    }

    /// 品質因數。
    pub fn q_factor(&self) -> f64 {
        (self.l / self.c).sqrt() / self.r
    }

    /// 複數電流。
    pub fn current(&self, v: f64, f: f64) -> Complex {
        Complex::new(v, 0.0) / self.impedance(f)
    }

    /// 對數刻度頻率掃描。
    pub fn sweep(&self, v: f64, f_start: f64, f_stop: f64, n: usize) -> Vec<Point> {
        let ratio = (f_stop / f_start).powf(1.0 / (n - 1) as f64);
        (0..n)
            .map(|k| {
                let freq = f_start * ratio.powi(k as i32);
                Point {
                    freq,
                    i_mag: self.current(v, freq).abs(),
                }
            })
            .collect()
    }
}
