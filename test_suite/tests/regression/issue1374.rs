use serde_derive::{Deserialize, Serialize};
use serde_test::{assert_tokens, Token};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Outer {
    a: i32,
    #[serde(flatten)]
    inner: Inner,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(untagged)]
enum Inner {
    Empty,
    WithFields { x: i32, y: i32 },
}

#[test]
fn flattened_untagged_enum_empty_variant() {
    assert_tokens(
        &Outer {
            a: 1,
            inner: Inner::Empty,
        },
        &[
            Token::Map { len: None },
            Token::Str("a"),
            Token::I32(1),
            Token::MapEnd,
        ],
    );
}

#[test]
fn flattened_untagged_enum_with_fields() {
    assert_tokens(
        &Outer {
            a: 1,
            inner: Inner::WithFields { x: 2, y: 3 },
        },
        &[
            Token::Map { len: None },
            Token::Str("a"),
            Token::I32(1),
            Token::Str("x"),
            Token::I32(2),
            Token::Str("y"),
            Token::I32(3),
            Token::MapEnd,
        ],
    );
}
