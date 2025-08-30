//Guessing the number game
use std::io; 
/*std is the standard library that comes in rust, we are using the io module 
This is called as prelude. use is the keyword just like import from py. 
std::io has the ability to take user input.*/
use rand::Rng; /*importing rng trait from rand crate.
The Rng trait defines methods that random number generators implement, and this trait must be in scope for us to use those methods.*/
use std::cmp::Ordering;
/*The ordering type is another enum and has the variants Less, Greater and Equal. These are the 3 outcomes when you compare 2 values. */

fn main() {
    println!("Hello player"); //macro that prints to the console
    let secret_number = rand::thread_rng()
        .gen_range(1..=100);
    //println!("The secret number is: {secret_number}");
    /*we called rand::thread_rng fun that gives us the particular random number genrator we are going to use,
    we called gen_range method on the randome number generator, its defined by Rng, 
    the gen/-range method takes a range expression as an argument and generates a random num in the range.
    syntax: start..=end, inclusive of both start and end. */
    loop{
        println!("Guess the number!");
        println!("please input your guess");
        let mut guess = String::new(); 
    /* we are here creating a variable to store value.
    let is used to create variables, and are immutable by default. 
    An example is "let apple =5", we created an variable apple and stored 5 in it, this value can't be changed anywhere.
    we use the keyword mut to make the variables mutable.
    the string::new is a func that returns new instance of a string. It uses UTF-8 encoding and is growable.
    "new()" is a associated function to string. associated function is a function that's implemented on a type.
    new() creates a new and empty string, its also common in other types.*/
    // therefore that line creates a new mutable variable that currently is empty instance of a string.
        io::stdin() /*Now we are calling stdin() from io module.*/
            .read_line(&mut guess)
            .expect("failed to read line");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num, //if phase successfully converts the string to num, it matches the Ok(num) pattern, and num will be stored in guess.
            Err(_) => {  // _ is a catch all value, doesnt care what, just want to catch all Err values.
                println!("Invalid input");
                continue;
            } // removed except, instead added a match exp, to check.
        };
    // Using match avoids the program from crashing.
    /* In rust we can have 2 varibles with same name, its called shadow variable,
    we use this feature when we want to convert a value from one type to another type.
    Here on the RHS, the guess is the previour varible of string type, the trim method removes whitespaces at the start and end,
    the parse converts a string ro another data type, and on LHS, we "u32" to specify the type we want to convert it to, 
    the ":" after guess tells rust we'll annotate the variable's type.
    u32 is unsigned 32 bit integer.
    just like read_line, if parse incounters any unconvertable string, it returns a result type of Err, which is why, we use except to handle it.
    */
        println!("you guessed: {guess}");
    /*if he hadn't imported the io library in the beginning, we still use it buy "std::io::stdin".
    The stdin() returns an instance of io::stdin(), can handle user input from terminal.
    read_line is a method from standard input to get input from user, the argument is &mut guess, to tell the read_line where the input should be stored.
    & is a reference, which gives you a way to let multiple parts of your code access one peice of data without needing to copy that data into memory multiple times.
    The read_line not just takes the input and store it in the string we have passed, but also returns an value,
    Result is an enumeration, also called enum, whcih is a type that can be in one of multiple possible states.
    We call each possible state as variant. The variants are ok and Err. The ok = operation successfull,
    Err = operation failed and contains a value of why and how it failed.
    When the result gives Err, the except method is executed, will display the message stored in it.
    Without the except methond, the program will get compiled but will give a warning.
    In println! the {} is a place holder, used to print values in the variable.
    When printing the value of a variable, the variable name can go inside the curly brackets. When printing the 
    result of evaluating an expression, place empty curly brackets in the format string, then
    follow the format string with a comma-separated list of expressions to print in each empty
    curly bracket placeholder in the same order. Printing a variable and the result of an
    expression in one call to println! would look like this:
    let x = 5;
    let y = 10;
    println!("x = {x} and y + 2 = {}", y + 2);
    This code would print x = 5 and y + 2 = 12*/
    // We need a random number generator, we will be using an external crate called rand, we have to add it to the toml file.
        match guess.cmp(&secret_number){
            Ordering::Less => println!("is Less than the secret number!"),
            Ordering::Greater => println!("is Greater than the secret number!"),
            Ordering::Equal => {
                println!("You win!");
                break; // to some out of the loop, if guessed right.
            } // no  comma needed for last arm.
        }
    }
    /*The cmp method Compares 2 values, can be called for anything that can be compared.
    Here it takes whatever you want to compare with: here its comaparing guess to secret_number. Then it returns a variant of the Ordering enum.
    We use "match" expression to decide what to do next based on which variant of Ordering was returned from the call to cmp with the values in guess and secret_number.
     Match takes the result from cmp, and then accourding to it, runs the needed arm, "=>" the code after this. 1 arm = a possible result.
    The arms are separated by commas. The code in the arm is run when the value given to match is the same as the pattern in the arm.
    Like switch in C, but unlike switch, it stops after the first match, no need of break statement.
     */
}

