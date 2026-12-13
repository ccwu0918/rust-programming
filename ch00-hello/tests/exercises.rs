use ch00_hello::*;

#[test]
fn greeting_works() {
    assert_eq!(greeting("金門"), "Hello, 金門!");
    assert_eq!(greeting("資工系"), "Hello, 資工系!");
    assert_eq!(greeting(""), "Hello, !");
}
