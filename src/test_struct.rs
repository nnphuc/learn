mod test_struct {
    #[allow(dead_code)]
    #[derive(Copy, Clone, Debug)]
    struct Point<T> {
        x: T,
        y: T,
    }

    #[allow(dead_code)]
    impl<T> Point<T> {
        fn x(&self) -> &T {
            &self.x
        }
        fn y(&self) -> &T {
            &self.y
        }
    }

    #[test]
    fn test_create_point() {
        let mut p = Point { x: 1, y: 1 };
        println!("{:?}", p);
        p.x += 1;
        println!("{:?}", p);
    }
}
