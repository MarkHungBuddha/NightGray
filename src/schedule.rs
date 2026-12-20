use crate::language::tr;
use serde::{Deserialize, Serialize};
pub const SECOND: i64 = 10_000_000;
const MIN: i64 = 60 * SECOND;
const DAY: i64 = 1440 * MIN;
pub fn clock(m: i64) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
pub fn parse_time(s: &str) -> Option<i64> {
    let (h, m) = s.split_once(':')?;
    if h.len() != 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m) = (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub start: String,
    pub end: String,
    pub tint: String,
    pub strength: u8,
    pub grayscale: bool,
}
impl Default for Slot {
    fn default() -> Self {
        Self {
            start: "".into(),
            end: "".into(),
            tint: "#FFD38A".into(),
            strength: 65,
            grayscale: false,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effect {
    pub rgb: [f32; 3],
    pub gray: bool,
}
pub const CLEAR: Effect = Effect {
    rgb: [1.; 3],
    gray: false,
};
impl Slot {
    pub fn effect(&self) -> Option<Effect> {
        let hex = self.tint.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) || self.strength > 100 {
            return None;
        }
        let n = u32::from_str_radix(hex, 16).ok()?;
        let rgb = [16, 8, 0].map(|shift: u32| {
            1. - self.strength as f32 / 100. * (1. - ((n >> shift) & 255) as f32 / 255.)
        });
        // Keep text visible even with a very dark custom tint.
        if rgb.iter().any(|&v| v < 0.15) || rgb.iter().all(|&v| v < 0.5) {
            return None;
        }
        Some(Effect {
            rgb,
            gray: self.grayscale,
        })
    }
    fn range(&self) -> Option<(i64, i64)> {
        let a = parse_time(&self.start)?;
        let b = parse_time(&self.end)?;
        (a != b).then_some((a, b))
    }
    fn covers(&self, m: i64) -> bool {
        self.range().is_some_and(|(a, b)| {
            if a < b {
                m >= a && m < b
            } else {
                m >= a || m < b
            }
        })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub enabled: bool,
    pub periods: Vec<Slot>,
    #[serde(default, skip_serializing_if = "zero")]
    pub until: i64,
    #[serde(default, skip_serializing_if = "no")]
    pub manual: bool,
}
fn zero(v: &i64) -> bool {
    *v == 0
}
fn no(v: &bool) -> bool {
    !*v
}
impl Default for Schedule {
    fn default() -> Self {
        Self {
            enabled: true,
            periods: vec![
                Slot {
                    start: "21:00".into(),
                    end: "01:00".into(),
                    ..Default::default()
                },
                Slot {
                    start: "01:00".into(),
                    end: "07:00".into(),
                    tint: "#FFBB66".into(),
                    strength: 75,
                    grayscale: true,
                },
            ],
            until: 0,
            manual: false,
        }
    }
}
impl Schedule {
    pub fn legacy(txt: &str) -> Self {
        let mut s = Self::default();
        let mut lines = txt.lines();
        if let (Some(Ok(a)), Some(Ok(b))) = (
            lines.next().map(str::parse::<i64>),
            lines.next().map(str::parse::<i64>),
        ) {
            if (0..1440).contains(&a) && (0..1440).contains(&b) && a != b {
                if (a, b) != (60, 420) {
                    let mut periods = vec![];
                    let mut from = 0;
                    let mode = |m| {
                        (
                            m >= 1260 || m < 420,
                            if a < b {
                                m >= a && m < b
                            } else {
                                m >= a || m < b
                            },
                        )
                    };
                    for m in 1..=1440 {
                        if m == 1440 || mode(m) != mode(from) {
                            let (warm, gray) = mode(from);
                            if warm || gray {
                                periods.push(Slot {
                                    start: clock(from),
                                    end: clock(m % 1440),
                                    strength: if warm { 65 } else { 0 },
                                    grayscale: gray,
                                    ..Default::default()
                                })
                            }
                            from = m;
                        }
                    }
                    s.periods = periods;
                }
                s.enabled = lines.next() != Some("0");
                s.until = lines.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                s.manual = s.until > 0 && lines.next() == Some("1");
            }
        }
        s
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(0..=3155378975999999999).contains(&self.until) || self.periods.len() > 1440 {
            return Err(tr("排程資料超出範圍", "Schedule values out of range").into());
        }
        let mut used = [0; 1440];
        for (i, p) in self.periods.iter().enumerate() {
            let n = i + 1;
            let (a, b) = p.range().ok_or_else(|| {
                translated!(
                    "第 {n} 段請填兩個不同的時間，格式為 HH:mm。",
                    "Period {n} needs two different times in HH:mm format."
                )
            })?;
            if p.effect().is_none() {
                return Err(translated!(
                    "第 {n} 段的色碼或強度無效，或顏色太暗。請使用 #RRGGBB 並調低強度。",
                    "Period {n} is too dark or invalid. Check #RRGGBB and strength."
                ));
            }
            for m in a..if a < b { b } else { b + 1440 } {
                let prev = &mut used[(m % 1440) as usize];
                if *prev != 0 {
                    return Err(translated!(
                        "第 {prev} 段與第 {n} 段的時間重疊。",
                        "Periods {prev} and {n} overlap."
                    ));
                }
                *prev = n;
            }
        }
        Ok(())
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        let s: Self = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| {
            translated!(
                "JSON 第 {} 行格式有誤。",
                "Invalid JSON on line {}.",
                e.line()
            )
        })?;
        s.validate()?;
        Ok(s)
    }
    pub fn encode(&self) -> String {
        serde_json::to_string_pretty(self).unwrap() + "\n"
    }
    pub fn index(&self, t: i64) -> Option<usize> {
        self.periods.iter().position(|p| p.covers(t % DAY / MIN))
    }
    pub fn want(&self, t: i64) -> Effect {
        let mut fx = if self.enabled {
            self.index(t)
                .and_then(|i| self.periods[i].effect())
                .unwrap_or(CLEAR)
        } else {
            CLEAR
        };
        if t < self.until {
            fx.gray = self.manual
        }
        fx
    }
    fn next(&self, t: i64) -> i64 {
        self.periods
            .iter()
            .filter_map(Slot::range)
            .flat_map(|(a, b)| [a, b])
            .map(|m| {
                let n = t - t % DAY + m * MIN;
                if n <= t {
                    n + DAY
                } else {
                    n
                }
            })
            .min()
            .unwrap_or(t + DAY)
    }
    pub fn switch(&mut self, t: i64) {
        self.manual = !self.want(t).gray;
        self.until = self.next(t)
    }
    pub fn pause(&mut self, t: i64, m: i64) {
        self.manual = false;
        self.until = if m > 0 {
            t + m * MIN
        } else {
            let mut n = self.next(t);
            for _ in 0..=self.periods.len() * 2 {
                if self.index(n - 1).is_some_and(|i| self.periods[i].grayscale)
                    && !self.index(n).is_some_and(|i| self.periods[i].grayscale)
                {
                    break;
                }
                n = self.next(n);
                if n >= t + DAY {
                    n = t + DAY;
                    break;
                }
            }
            n
        };
    }
    pub fn resume(&mut self, t: i64) {
        if t < self.until {
            self.until = 0;
            self.manual = false
        } else {
            self.enabled = !self.enabled
        }
    }
    pub fn detail(&self, t: i64) -> String {
        if self.until > t {
            let s = (self.until - t + SECOND - 1) / SECOND;
            translated!(
                "還有 {:02}:{:02}:{:02} 恢復原設定",
                "Resumes in {:02}:{:02}:{:02}",
                s / 3600,
                s / 60 % 60,
                s % 60
            )
        } else if !self.enabled {
            tr("自動排程已停用", "Schedule disabled").into()
        } else if self.periods.is_empty() {
            tr("尚未新增時段", "No periods yet").into()
        } else {
            let next = self.next(t);
            format!(
                "{} {}",
                clock(next % DAY / MIN),
                if self.index(next).is_none() {
                    tr("恢復原色", "Restore original colors")
                } else {
                    tr("切換到下一個時段", "Next period")
                }
            )
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_day() {
        let a = Schedule::default();
        for m in 0..1440 {
            let f = a.want(m * MIN);
            assert_eq!(f.gray, (60..420).contains(&m));
            assert_eq!(f.rgb != CLEAR.rgb, m >= 1260 || m < 420);
            assert_eq!(parse_time(&clock(m)), Some(m));
        }
    }
    #[test]
    fn overrides() {
        let mut a = Schedule::default();
        let fx = a.want(90 * MIN);
        for n in [15, 30, 60] {
            a.pause(90 * MIN, n);
            assert_eq!(a.want(90 * MIN).rgb, fx.rgb);
            assert!(!a.want((90 + n) * MIN - 1).gray);
            assert!(a.want((90 + n) * MIN).gray)
        }
        a.pause(1320 * MIN, 0);
        assert_eq!(a.until, DAY + 420 * MIN);
        a.resume(DAY);
        a.switch(DAY + 60 * MIN);
        assert!(!a.want(DAY + 120 * MIN).gray);
    }
    #[test]
    fn config() {
        let mut a = Schedule::legacy("60\n420\n1\n0\n1");
        assert_eq!(Schedule::parse(&a.encode()).unwrap(), a);
        for bad in ["24:00", "05:60", "01", "-1:00", "21:00", "01:01"] {
            a.periods[0].end = bad.into();
            assert!(a.validate().is_err())
        }
        assert!(Schedule::parse("{}").is_err());
    }
    #[test]
    fn custom() {
        let mut a = Schedule::legacy("1350\n480\n1\n0\n0");
        a.validate().unwrap();
        assert!(a.want(455 * MIN).gray);
        assert_eq!(a.want(455 * MIN).rgb, CLEAR.rgb);
        let mut p = a.periods.pop().unwrap();
        p.tint = "#000000".into();
        p.strength = 100;
        assert!(p.effect().is_none());
        p.strength = 0;
        assert_eq!(p.effect().unwrap().rgb, CLEAR.rgb);
    }
}
#[test]
fn published_example_matches_defaults() {
    let sample = include_str!("../schedule.example.json");
    assert_eq!(Schedule::parse(sample).unwrap(), Schedule::default());
}
