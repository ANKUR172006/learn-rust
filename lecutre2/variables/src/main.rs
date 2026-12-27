// fn main() {
//    let mut x:i32=5;
//    println!("the value of x is: {}", x);
//     x=6;
//    println!("the value of x is: {}", x);


//    //shadowing
//    let y=5;
// println!("the vlaue is :{}",y );

// let y=6;
// println!("the vlaue is :{}",y );
// //it works

// //alos in inner scope the  vaibale slast till onyin inner shcpw

// //but lets now give them diff type of varibales
//  let y="hello";
// println!("the vlaue is :{}",y );


// //
// // now see this case

// let mut a =5;


// a="tere chutad";

// println!("{}",a);


// // conclusion in rust you can shadow a variable with a new variable of a different type, but you cannot change the type of a mutable variable once it has been set.
// }



fn main(){
    // constants
    // if we remove its tyow there will be error


    const MAX_POINTS:u32=100_000;
    println!("this is the value: {}", MAX_POINTS);

    //also

    let x;
    x=5; 
    println!("the value of x is: {}", x);

    //declarung and then assigning vlaue is not allowed in case of constants



    // shadowing in constants

    const MAX_POINTS:u32=200000;
print!("that the vlaue:{}", MAX_POINTS);

// shadowing not wors in constantas



   
}

    




