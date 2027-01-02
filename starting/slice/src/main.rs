fn main() {
    let mut s = String::from("Hello world");
    let hello = &s[..5];

    println!("{hello}"); // easy!

    s.push('!'); // should fail as hello is a unmut ref, and push takes a mutable reference as a
    // borrow

    println!("{hello}");
    // if we don't use hello, rust is smart enough to not throw the error.
}
