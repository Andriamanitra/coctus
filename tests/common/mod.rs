use coctuslib::stub;

pub fn test_stub_builder(language: &str, generator: &str, expected: &str) {
    let received = stub::generate(language, generator).unwrap().as_str().trim().to_string();
    let expected = expected.trim();

    assert_eq!(expected.lines().count(), received.lines().count());
    for (r, e) in expected.lines().zip(received.lines()) {
        assert_eq!(r, e)
    }
}
