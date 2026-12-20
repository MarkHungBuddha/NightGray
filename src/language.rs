use std::cell::Cell;
thread_local! {static ENGLISH:Cell<bool>=const {Cell::new(true)}}
pub fn english() -> bool {
    ENGLISH.get()
}
pub fn select(en: bool) {
    ENGLISH.set(en)
}
pub fn tr(zh: &'static str, en: &'static str) -> &'static str {
    if english() {
        en
    } else {
        zh
    }
}
pub fn preference(value: &str, ui: u16) -> bool {
    match value.trim() {
        "en" => true,
        "zh-TW" => false,
        _ => ui & 0x3ff != 4,
    }
}
macro_rules! translated {
 ($zh:literal,$en:literal $(,$arg:expr)* $(,)?)=>{
 if crate::language::english(){format!($en $(,$arg)*)}else{format!($zh $(,$arg)*)}
 }
}
#[test]
fn locale_selection() {
    assert!(preference("", 0x409));
    assert!(!preference("", 0x404));
    assert!(preference("en", 0x404));
    assert!(!preference("zh-TW", 0x409));
}
#[test]
fn schedule_messages() {
    use crate::schedule::Schedule;
    let mut s = Schedule::default();
    s.periods[0].end = "02:00".into();
    for en in [true, false] {
        select(en);
        assert_eq!(s.validate().unwrap_err().is_ascii(), en);
        assert_eq!(s.detail(0).is_ascii(), en);
        assert_eq!(Schedule::parse("{").unwrap_err().is_ascii(), en);
    }
}
