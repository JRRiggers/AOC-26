use std::{ collections::{HashMap, HashSet}, fs::File, io::Read, ops::Index, str, sync::Arc};

fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let linez:Vec<&str>=contents.split("\r\n").collect();
    let min=1514;
    let read_length=16;
    let l1: Vec<&str>=linez[0].split(" ").collect();
    let seed=l1[1];
    let mut pass:Vec<char>=seed.chars().collect();
    println!("seed: {:?}",pass);
    let big: i64=100000000000000;
    //let rhs: f64=((2 as f64*(find) as f64) as f64+1 as f64).sqrt();
    //let counts=rhs.ceil() as i64;
    //length +sum[i..inf]>min+100,000,000,000,000 , find i
    //sum=i/2(i+1)
    //2sum=i^2+i
    //(i+1)^2-1=

    //p1
    // while pass.len()<(read_length+min) as usize {
    //     let mut section: Vec<char>=pass[i..i+i+1].to_vec();
    //     section.reverse();
    //     for j in 0..section.len()
    //     {
    //         pass.push(section[j]);
    //     }
    //     i+=1;
    //     //println!("{}",i);
    // }

    //p2
    let mut longpass:Vec<char>=Vec::new();
    for i in 0..read_length
    {
        let index=big+i+min-1;
        //let index=big+60+i-1;
        println!("index: {}",index);
        longpass.push(find_letter(index, &pass));
    }
    println!("long password: {:?}",longpass);

    //println!("Pass is {:?}",&pass[min as usize-1..min as usize-1+read_length as usize]);

}

//p2
fn find_letter(mut index:i64,pattern:&Vec<char>)->char
{
    println!("{}",pattern.len() as i64);
    while index+1>pattern.len() as i64 {
        let counts=(1+ ((8*(index-pattern.len() as i64)+1)as f64).sqrt() as i64)/2;
        let offset=index-pattern.len() as i64-((counts-1)*(counts))/2 ;
        index=2*counts-2-offset;
        println!("index: {}, n: {},pos: {}",index,counts,offset);
    }
    return pattern[index as usize];
}
