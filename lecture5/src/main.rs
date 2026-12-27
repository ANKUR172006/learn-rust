// // control flow//
//   enum Coin{
//     Penny,
//     Nickel,
//     Dime,   
//     Quarter,
// }

// fn main(){
  

// // println!("{}", value_in_cents(Coin::Quarter));

// // }


// // fn bo(condition:bool)->i32{

// //     let num:i32=if condition{
// //             5
// //     }


// // else{
// //     6
// // };
// //      num


// loop{
//     println!("Hello Sirji", );
// }
//  }



// // match constructor 
// fn value_in_cents(coin:Coin)->u32{
  

//     match coin{
//         Coin::Penny=>1,
//         Coin::Nickel=>5,
//         Coin::Dime=>10,
//         Coin::Quarter=>25,
//     }
// }


// fn  main(){
// let mut counter=10;
// let result =loop{
//     counter+=1;
//     if counter==20{
//         break counter*2;
//     }
// };
// println!("the result is {}",result); 
// while counter!=0{
//     println!("{}!", counter);
//     counter-=1;//
//     // wait for one second
//     std::thread::sleep(std::time::Duration::from_secs(1));

//     println!("Liftoff!", );
// }

// let a = [10,20,30,40,50];
// for element in a{
//     println!("{}!", element);
// }

// let s="hello world";
// for c in s.chars(){
//     println!("the vlaue is :{}",c );
// }
// for numer in 1..4 {
//     println!("the vlaue is :{}",numer );
// }

// println!("stop!!!!!!!!!" );
// }


fn main(){
    for number in  1..=100 {
        if number%3==0 && number%5==0 {
            println!("fizzbuzz");
        }
        else if number%3==0 {
            println!("fizz" );
        }
        else if number%5==0 {
            println!("buzz");
        }
        else{
            println!("{}",number );
        }
    }
}

