use crate::schedule::{Effect, CLEAR};
fn matrix(f: Effect) -> MAGCOLOREFFECT {
    let mut m = if f.gray { GRAY } else { NORMAL };
    for row in m.transform.chunks_exact_mut(5).take(3) {
        for (cell, k) in row.iter_mut().zip(f.rgb) {
            *cell *= k;
        }
    }
    m
}
use windows_sys::Win32::UI::Magnification::*;
const NORMAL: MAGCOLOREFFECT = MAGCOLOREFFECT {
    transform: [
        1., 0., 0., 0., 0., 0., 1., 0., 0., 0., 0., 0., 1., 0., 0., 0., 0., 0., 1., 0., 0., 0., 0.,
        0., 1.,
    ],
};
const GRAY: MAGCOLOREFFECT = MAGCOLOREFFECT {
    transform: [
        0.299, 0.299, 0.299, 0., 0., 0.587, 0.587, 0.587, 0., 0., 0.114, 0.114, 0.114, 0., 0., 0.,
        0., 0., 1., 0., 0., 0., 0., 0., 1.,
    ],
};
fn same(a: &MAGCOLOREFFECT, b: &MAGCOLOREFFECT) -> bool {
    a.transform
        .iter()
        .zip(b.transform)
        .all(|(x, y)| (x - y).abs() < 0.0001)
}
#[derive(Default)]
pub struct Filter {
    active: bool,
    owned: Option<MAGCOLOREFFECT>,
}
impl Filter {
    pub fn apply(&mut self, fx: Effect) -> &'static str {
        unsafe {
            let want = fx != CLEAR;
            if !self.active && !want {
                return "off";
            }
            if !self.active {
                self.active = MagInitialize() != 0
            }
            let mut actual = NORMAL;
            if !self.active || MagGetFullscreenColorEffect(&mut actual) == 0 {
                return "unavailable";
            }
            // Only undo the matrix we applied ourselves.
            if !same(&actual, &NORMAL) && !self.owned.as_ref().is_some_and(|m| same(&actual, m)) {
                self.owned = None;
                return "other filter";
            }
            let target = matrix(fx);
            if !same(&actual, &target) {
                if MagSetFullscreenColorEffect(&target) == 0 {
                    return "unavailable";
                }
                self.owned = want.then_some(target);
                if MagGetFullscreenColorEffect(&mut actual) == 0 || !same(&actual, &target) {
                    return "unavailable";
                }
            }
            if want {
                if fx.gray {
                    "gray"
                } else {
                    "tint"
                }
            } else {
                MagUninitialize();
                self.active = false;
                self.owned = None;
                "off"
            }
        }
    }
}
impl Drop for Filter {
    fn drop(&mut self) {
        self.apply(CLEAR);
        if self.active {
            unsafe {
                MagUninitialize();
            }
        }
    }
}

#[test]
fn combined() {
    let f = Effect {
        rgb: [1., 0.8, 0.6],
        gray: true,
    };
    let m = matrix(f);
    for i in [0, 5, 10] {
        assert!((m.transform[i] * 0.6 - m.transform[i + 2]).abs() < 0.00001);
    }
    assert!(same(&matrix(CLEAR), &NORMAL));
    assert_eq!(matrix(Effect { gray: false, ..f }).transform[12], 0.6);
}
