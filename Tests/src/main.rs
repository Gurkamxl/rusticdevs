#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }

    #[test]
    fn larger_can_hold_smaller() {
        let larger = String::from("larger");
        let smaller = String::from("smaller");

        assert!(larger > smaller);
    }

    #[test]
    #[should_panic]
    fn my_first_panic_test() {
        panic!("Make this test fail");
    }
}
