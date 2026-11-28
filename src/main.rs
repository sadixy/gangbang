fn main() {
    let key: &str = "VGE875'AI";

    const PASSWORD: &str = "pjt'TaRWyU30";

    let mut c;

    for i in 0..= PASSWORD.len() {
        let a = key.chars().nth(i).unwrap() as u8;
        let b = PASSWORD.chars().nth(i).unwrap() as u8;
        c = (a ^ b) as char;
        println!("{:?}", c);
    }
}
