mod test_ref {

    #[test]
    fn test_rc() {
        use std::rc::Rc;
        use std::cell::RefCell;

        let a = Rc::new(RefCell::new(5));
        let b = Rc::clone(&a);

        *a.borrow_mut() = 10; // Now we can modify the value

        println!("a: {}, b: {}", a.borrow(), b.borrow());
        println!("Reference count: {}", Rc::strong_count(&a));

    }
}
