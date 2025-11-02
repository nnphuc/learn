mod test_lifetime {
    fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
        if a.len() > b.len() {
            a
        } else {
            b
        }
    }

    #[test]
    fn test_longest_str() {
        println!(
            "{0}",
            longest(
                String::from("hello").as_str(),
                String::from("banana").as_str()
            )
        );
    }
}
