
enum TrafficLight{
    Red,
    Yellow,
    Green,}fn main() {
   //data types in rust
   //  scaler types
   //
//    integrs
//    floating point numbers
//    boolean
//    chracter
// compoud types
//-tuples\
//-arrays
//custom types
//-enums
//-structs





//integera

// tuples

let tup: (i32,f64,char) = (500,6.4,'a');





//dewstructuring

let (x,y,z)=tup;

println!("THE VLAUE OF Y IS: {}",y);
//acess by index
let five_hundred = tup.0;
let six_point_four = tup.1;
let x_char=tup.2;
println!("THE VLAUE OF x IS: {}",x);
println!("THE VLAUE OF five_hundred IS: {}",five_hundred);
println!("THE VLAUE OF six_point_four IS: {}",six_point_four);
println!("THE VLAUE OF x_char IS: {}",x_char);

// arrays

let arr=[1,2,3,4,5];
println!("THE VLAUE OF arr IS: {:?}",arr);
println!("the vlaue of the forst element is :{}",arr[0]);

// 

//custom data types

//structs      
struct User{
    username:String,
    age:u32,
}

let mut user1=User {
    username:String::from("john"),
    age:25,



};
let light = TrafficLight::Red;

match light
{
    
    TrafficLight::Red => println!("Stop"),
    TrafficLight::Yellow => println!("Slow down"),
    TrafficLight::Green => println!("Go"),
}






}
