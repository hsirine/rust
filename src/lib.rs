pub fn hello_world() -> String {
    String::from("Hello, world!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello_world_output() {
        let result = hello_world();
        assert_eq!(result, "Hello, world!");
    }
}
