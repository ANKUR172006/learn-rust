fn main() {

    //slices


    //example slcie of an array of chractascter

    let arr:[char;5]=['a','a','a','a','a'];
    let slice:&[char]=&arr[1..3];
    println!("{:?}",slice );


    //example slice of vecotr of integers
    //vector are resizable arrays

    let vec:Vec<i32>=vec![10,12,13,1,4];
    let slice:&[i32]=&vec[3..4];
    println!("{:?}",slice);

    //third example

    let s:String=String::from("hello world");
    let world:&str=&s[6..11];
    let hello:&str=&s[0..5];
     println!("{:?}",hello);
     println!("{:?}",world );

     //ranges shortcut for slices

     let t:String=String::from("tommy go bakc");
    //  let slice=&t[0..3];
    
    //  let slice=&t[..3]
    //  println!("{}",slice );



    // also we can do in &t[..] for js8t remving last lette

     let len:usize=t.len();
     println!("{}", &t[3..len]);

}




