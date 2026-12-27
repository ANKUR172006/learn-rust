// // fn main() {

// //    // boorowing and refrences

// // let i=4;
// // calling(i);
// // println!("after callig  the function tr value f i :{}",i);

// // let s= String::from("Hello");

// // call_string(s);
// // println!("now lets print string :{}",s);
   
// // }


// // fn calling(i: i32){
// // println!("the number is : {}",i);
// // }

// // fn call_string(s:String){

// // print!("print hte string{}",s );
// // }




// fn main (){
// // let s1: String=String::from("hello");
// // let len: usize=calculate_length(&s1);
// // println!("the lenfgh of '{}'is {}",s1,len);


// // let mut s=String::from("hello");
// // let s1=&mut s;
// // let s2=&mut s

// // println!("{},{}",s1,s2);
// // }

// // we cannot have multiple borrwn in smae scope but


// let mut s=String::from("hello");
// {
//    let s1=&mut s;
//    s1.push_str(",world");
// }

// let s2=&mut s;
// s2.push_str("hey");


// println!("s2 is{}",s2 );





// }

   




//  dangling refrences

fn main (){
   let ref_vlaue=no dangle();
   println!("{}",ref_vlaue);
}
fn no_dangle()->String{
   let s=String::from("helo")
}