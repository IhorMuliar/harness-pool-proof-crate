pub fn show(x: u64) -> String {
    itoa::Buffer::new().format(x).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(show(42), "42");
    }

    #[test]
    fn no_network() {
        assert!(std::net::TcpStream::connect("1.1.1.1:443").is_err());
    }
}
