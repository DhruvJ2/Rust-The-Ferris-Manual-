fn main() {
   /***
   Scalar Types

    Signed integers: i8, i16, i32, i64, i128 and isize (pointer size)
    Unsigned integers: u8, u16, u32, u64, u128 and usize (pointer size)
    Floating point: f32, f64
    char Unicode scalar values like 'a', 'α' and '∞' (4 bytes each)
    bool either true or false
    The unit type (), whose only possible value is an empty tuple: ()

   ***/

    let a: i32 = -5;
    let b: u32 = 5;
    let c: f32 = 3.02;
    let alphabet: char = '👍';
    let flag: bool = true;
    let mut mutable = 12; // Mutable `i32`
    println!("Mutable Variable Before: {}", mutable);
    mutable = 21;
    println!("Mutable Variable After: {}", mutable);

   /***
   Compound Types

    Arrays like [1, 2, 3]
    Tuples like (1, true)

   ***/
    let my_array: [i32; 5] = [1,2,3,4,5];
    let my_tuple: (i32, u32, f32, char, bool) = (a, b, c, alphabet, flag);

    println!("Array: {:?}", my_array);

    println!("Tuple: {}", my_tuple.4); 
    println!("Signed integer: {}", my_tuple.0);
    println!("Unsigned integer: {}", my_tuple.1);
    println!("Float: {}", my_tuple.2);
    println!("Character: {}", my_tuple.3);
    println!("Boolean : {}", my_tuple.4);

}
