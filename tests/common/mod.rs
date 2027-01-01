use coctuslib::stub;
use indoc::indoc;

pub const SUMMARY_GENERATOR: &str = indoc! {r##"
    read anInt:int
    read aFloat:float
    read Long:long
    read aWord:word(1)
    read boolean:bool
    read ABC1ABc1aBC1AbC1abc1:int
    read STRING:string(256)
    read anInt2:int aFloat2:float Long2:long aWord2:word(1) boolean2:bool
    loop anInt read x:int
    loop anInt read x:int f:float
    loop anInt loop anInt read x:int y:int
    loopline anInt x:int
    loopline anInt w:word(50)
    loopline anInt x:int f:float w:word(50)
    write result

    OUTPUT
    An output comment

    write join(anInt, aFloat, Long, boolean)

    write join(aWord, "literal", STRING)

    STATEMENT
    This is the statement

    INPUT
    anInt: An input comment over anInt
"##};

pub fn test_stub_builder(language: &str, generator: &str, expected: &str) {
    let received = stub::generate(language, generator).unwrap().as_str().trim().to_string();
    let expected = expected.trim();

    assert_eq!(expected.lines().count(), received.lines().count());
    for (r, e) in expected.lines().zip(received.lines()) {
        assert_eq!(r, e)
    }
}
