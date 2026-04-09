//  * OWNERSHIP, BORROWING AND SLICE TYPES.

// Lets start by understanding how data is stored.  This will  help us in understanding on how, why and where it is accessed and managed.

// Assume you have a company which receives and distributes items.

// Stack - This is the office, it holds sizeable items, such as office desks, where employees work and other small things. In our case small data such as integers

// Heap - This is the store/warehouse where you keep you  large stocks, the warehouse is large since you may not be sure the amount of items you are keeping in there. In our case huge data such as strings since you may add or shorten.

// Pointers - Since you have many and differnt items in the warehouse, you dont need to check everytime how many items are there, instead you have the receipts(pointer) which you store in the office(stack).In our case references.


// Borrowing and ownership in rust.
// Borrowing refers to how data is accessed and managed.
// Imagine you own a rare book(data) and you friends want to read it, so you lend it to them without giving ownership.

// We have two concepts in borrowing. (mutable borrowing and immutable borrowing)
// Immutable borrowing (&) -> This is when you lend you friends the book and they can read it without changing or writing anything on it. In our case its when we are using the same data without changing it.
// Mutable Borrowing (& mut) -> Lets say you hire an editor and you want him to change something in that book, then only him can change and no one is allowed to look at it.

// (& mut) -> In rust this is helpful coz avoids the data race(When users are reading and the text on the book is been changed) by rust saying. "Hey, we are changing something and no one is allowed to look at it".

// You ca have as many immutable references as you want. References are like pointers to values that we want

// Example
// * 1.Immutable Borrowing(readers only)

fn main (){
    immutable_borrow();
    mutable_borrow();
    this_string();
    this_slice();
}

fn immutable_borrow(){
    let y = String::from("Check this");
    let len = calculate_length(&y);
    println!("The length of '{}' is {}", y, len);
}

fn calculate_length(s: &String) -> usize{
    s.len()
}

// * 2. Mutable Borrow.
fn mutable_borrow(){
    let mut v = String::from("Yoh Man");
    change(& mut v);
    println!("{}", v);
}

fn change(some_string: & mut String){
    some_string.push_str(", where are you?")
}


// * The Slice Type.
// A slice is a reference(borrow) to a contiguous sequence of elements in a collection (like a string or an array).

// You own a loaf of bread(String) and you want to see few slices(slice).

// A slice is always within a stack while the bread is within the heap.

// Imagine you have a very large book(string) and you want to refer to a few lines which inpires you, so instead of copying them elsewhere,you take a highlighter and mark them

// ! A slice is a 'Fat Pointer' and contains 2 things.

// The starting address - Where in the heap the sequence begins.
//  The length. How many items from that point foward are included in the slice.

// A slice follows the same strict rules as borrow and ownership.
// You cannot change the original string.

// ! &str VS String.

// String -> The owned loaf of bread on the heap.
// &str(string slice) -> A reference to the type of a string.

fn  this_string(){
   let c = String::from("Hello Bernard");
   let d = &c[..];
   println!("The value of c is {}", d);
}


//  ! You cannot change the original string till it is printed out.

//  * The Universal Input.
//In Rust, it is best practice to use slices in functions because because they can accept both strings and string literals.

fn this_slice (){
    let my_string = String::from("Hello");
    let my_literal = "World";

    print_message(& my_string);
    print_message(my_literal);
}

fn print_message(message : &str){
    println!("Message: {}", message)
}


