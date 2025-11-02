mod test_function {
    use std::sync::mpsc::Sender;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn add() {
        println!("1+2 = {0}", 1 + 2);
    }

    #[test]
    fn test_channel() {
        use std::sync::mpsc::channel;
        use std::thread;

        let (sender, receiver) = channel();

        // Spawn off an expensive computation
        thread::spawn(move || {
            expensive_computation(sender);
        });

        // Do some useful work for a while

        thread::spawn(move || loop {
            let data = receiver.recv();
            if data.is_err() {
                continue;
            }
            println!("receive {:?}", data.unwrap());
        });
        sleep(Duration::from_secs(10));
    }

    fn expensive_computation(sender: Sender<i32>) {
        println!("begin expensive_computation");
        sleep(Duration::from_secs(3));
        for i in 1..10 {
            sender.send(i).unwrap();
            sleep(Duration::from_secs(1));
        }
        println!("done expensive_computation");
    }
}
