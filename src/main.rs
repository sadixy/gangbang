fn main() {
    let key: &str = "VGE875'AI";

    let password: &str = "pjt'TaRWyU30";

    for i in 0..= password.len() {
        let a = key.chars().nth(i).unwrap() as u8;
        let b = password.chars().nth(i).unwrap() as u8;
        let c = (a ^ b) as char;
        println!("{}", c);
    }
}
