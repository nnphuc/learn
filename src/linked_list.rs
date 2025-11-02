#[allow(dead_code)]
mod linked_list {
    type Link<T> = Option<Box<Node<T>>>;
    #[derive(Debug)]
    struct Node<T> {
        value: T,
        next: Link<T>,
    }

    #[derive(Debug)]
    pub struct LinkedList<T> {
        head: Link<T>,
    }

    impl<T> LinkedList<T> {
        pub fn new() -> Self {
            LinkedList { head: None }
        }

        pub fn push(&mut self, value: T) {
            let new_node = Box::new(Node {
                value,
                next: self.head.take(),
            });
            self.head = Some(new_node);
        }

        pub fn pop(&mut self) -> Option<T> {
            self.head.take().map(|node| {
                self.head = node.next;
                node.value
            })
        }

        pub fn to_vec(&self) -> Vec<&T> {
            let mut vec = Vec::new();
            let mut current = &self.head;
            while let Some(node) = current {
                vec.push(&node.value);
                current = &node.next;
            }
            vec
        }

        pub fn top(&self) -> Option<&T> {
            self.head.as_ref().map(|node| &node.value)
        }
    }

    #[test]
    fn test_linked_list() {
        let mut list = LinkedList::new();
        list.push(1);
        list.push(2);
        list.push(3);

        println!("list : {:?}", list);
        println!("top : {:?}", list.top());
        println!("to_vec : {:?}", list.to_vec());

        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), None);
    }
}
