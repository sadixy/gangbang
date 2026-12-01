fn main() {

    const KEY: &str = "pjt'TaRWyU30";

    // A word we want to decrypt
    const PASSWORD: &str = "VGE875'AI";

    // An array to store symbols to display whole password in one line
    let c: &mut [char; PASSWORD.len()] = &mut['x'; PASSWORD.len()];

    print!("Decrypted password is: ");

    for i in 0.. PASSWORD.len() {

        // Analizing every string to characters so we can work on them
        let a = PASSWORD.chars().nth(i).unwrap() as u8; 
        let b = KEY.chars().nth(i).unwrap() as u8;

        // Assigning XOR-ed value to array's elements
        c[i] = (a ^ b) as char;
        
        print!(" {:#?}", c[i]);
    }
}
