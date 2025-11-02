mod test_function;
mod test_struct;
mod test_lifetime;
mod test_ref;
mod linked_list;
mod shared_list;
mod dheap;

fn main() {
    println!("Hello, world!");
    let x = vec![1, 2, 3, 4];
    println!("{:?}", x);
    x.iter().for_each(move |x1| println!("item  {:?}", x1));

}
