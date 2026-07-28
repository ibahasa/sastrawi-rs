// Regression (0.5.3): morphophonemic restoration must win over a coincidental bare dictionary word.
//
// Before 0.5.3, `remove_prefixes` returned the bare stripped form whenever it happened to be in the
// dictionary — BEFORE trying the recoded root. Since "asak"/"apu" are valid words, "memasak" stemmed
// to "asak" and "menyapu" to "apu". "menulis"→"tulis" only worked by luck ("ulis" isn't a word).
use sastrawi::{Dictionary, Stemmer};

#[test]
fn recoding_wins_over_coincidental_bare_form() {
    let d = Dictionary::new();
    let s = Stemmer::new(&d);
    for (input, expect) in [
        // mem-/men-/meny- : recoding is the true root (bare vowel form would need meng-)
        ("memasak", "masak"),
        ("menyapu", "sapu"),
        ("menulis", "tulis"),
        ("membaca", "baca"),
        ("memukul", "pukul"),
        // pe- mirror
        ("pemasak", "masak"),
        ("penyapu", "sapu"),
        ("penulis", "tulis"),
    ] {
        assert_eq!(s.stem_word(input).as_ref(), expect, "stem_word(\"{input}\")");
    }
}

#[test]
fn meng_peng_vowel_root_stays_bare() {
    // meng-/peng- + vowel: the bare vowel-initial root is correct — must NOT become the k-recoding
    // ("mengaku" → "aku", never "kaku").
    let d = Dictionary::new();
    let s = Stemmer::new(&d);
    for (input, expect) in [
        ("mengaku", "aku"),
        ("mengambil", "ambil"),
        ("mengukur", "ukur"),
        ("pengaku", "aku"),
    ] {
        assert_eq!(s.stem_word(input).as_ref(), expect, "stem_word(\"{input}\")");
    }
}
