// fn main(){
//     // ownership

//  // s is noot  valid hereitis not yet declared

//     let mut s=String::from("hello");
//     s.push_str(", world!");

//     println!("{}",s );


//     // valid till here 
// }
// // and now its out of scopeb, we call drop


fn main(){
    let s1=String::from("hello");
    let s2=s1.clone();  // assign s1 to s2


    // print s1
    println!("{}",s1 );
    //print s2
      println!("{}",s2 );


      // print

}