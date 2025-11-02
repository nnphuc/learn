#[allow(dead_code)]
mod shared_list {
    use std::rc::Rc;
    use std::cell::RefCell;

    type Link<T> = Option<Rc<RefCell<Node<T>>>>;

    #[derive(Debug)]
    struct Node<T> {
        value: T,
        next: Link<T>,
    }

    #[derive(Debug)]
    pub struct SharedList<T> {
        head: Link<T>,
    }

    impl<T: Default> SharedList<T> {
        pub fn new() -> Self {
            SharedList { head: None }
        }

        pub fn push(&mut self, value: T) {
            let new_node = Rc::new(RefCell::new(Node {
                value,
                next: self.head.take(),
            }));
            self.head = Some(new_node);
        }

        pub fn pop(&mut self) -> Option<T> {
            self.head.take().map(|node| {
                let mut node = node.borrow_mut();
                let next = node.next.take();
                self.head = next;
                std::mem::take(&mut node.value)
            })
        }
    }

    #[test]
    fn test_shared_list() {
        let mut list = SharedList::new();
        list.push(1);
        list.push(2);

        // We can have multiple references to the same node
        if let Some(head) = &list.head {
            let head_ref1 = Rc::clone(head);
            let head_ref2 = Rc::clone(head);

            println!("Value through ref1: {:?}", head_ref1.borrow().value);
            println!("Value through ref2: {:?}", head_ref2.borrow().value);

            // Can modify through any reference
            head_ref1.borrow_mut().value = 42;
            println!("Modified value through ref2: {:?}", head_ref2.borrow().value);
        }
    }
}
