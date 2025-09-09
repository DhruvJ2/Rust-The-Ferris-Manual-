fn main() {
    let x: u8 = 12; // 0-255
    let y: u8 = 10; //(-128)-127

    /*
        Arithmatic Operators 
    */
    //Addition
    println!("{}", x + y);
    //Subtraction
    println!("{}", x - y);
    //Multiplication
    println!("{}", x * y);
    //Division
    println!("{}", x / y);
    //Modulus
    println!("{}", x % y);

    /*
        Type Casting
        - Variable type after value (e.g.: x = 10i8)
        - Variable type with underscore after value (e.g.: x = 10_i8)
        - 'as' after value (e.g.: x = 10 as i8) [Explicit Type conversion]
    */
    let x = 12_i8; 
    let y = 10_i8;
    println!("{}", x+y);
}
