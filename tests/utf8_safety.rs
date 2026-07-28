// Regression (0.5.2): input non-ASCII (loanword/diacritics) must NOT trigger the byte-slice panic
// (`byte index N is not a char boundary`). It is returned unchanged — not an Indonesian root.
use sastrawi::{Dictionary, MorphAnalyzer, Stemmer};

#[test]
fn non_ascii_words_do_not_panic() {
    let dict = Dictionary::new();
    let stemmer = Stemmer::new(&dict);
    for w in ["café", "josé", "nêrakakatut", "naïve", "Malmö", "Zoë", "Beyoncé"] {
        let out = stemmer.stem_word(w);
        assert_eq!(out.as_ref(), w.to_lowercase(), "stem_word altered non-ASCII `{w}`");
    }

    let ma = MorphAnalyzer::new();
    for w in ["café", "nêrakakatut", "naïve"] {
        let a = ma.analyze(w); // must not panic
        assert!(!a.has_affix, "non-ASCII `{w}` should not be affix-analyzed");
    }
}

#[test]
fn ascii_stemming_still_works() {
    let dict = Dictionary::new();
    let stemmer = Stemmer::new(&dict);
    // Guard must not disturb normal Indonesian stemming.
    assert_eq!(stemmer.stem_word("makanan").as_ref(), "makan");
    assert_eq!(stemmer.stem_word("keadilan").as_ref(), "adil");
    assert_eq!(stemmer.stem_word("berlari").as_ref(), "lari");
}
