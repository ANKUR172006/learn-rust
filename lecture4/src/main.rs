// fn main() {
//   println!("Hello, world!");  
// }

// fn answer() -> i32 {
//     return 42;
// }



//
// statements and expressios
// fn main1(){
//     let x=42;// statement
//     // let x=(let y=42);// errorororororro
//     println!("{}", );

// }

fn main(){
    let _x=42;
    let y={
        let x=43;
        x+1
    };
    println!("the value of y is: {}",y);

    let (sum, diff) = sum_diff(5, 10);
    println!("Sum and diff is {:?}", (sum, diff));



}


fn sum_diff(x:i32,y:i32)->(i32,i32){
    (x+y, x-y)
}


  
// frp early return we can also add return