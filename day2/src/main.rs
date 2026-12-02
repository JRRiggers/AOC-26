use std::{collections::HashMap, fs::File, io::Read, sync::Arc};

//const LIST:[char;6]=['r','o','y','g','b','v'];


fn main() {
    println!("Hello, world!");
    let hashh:HashMap<char,i16> =HashMap::from([('r',0),('o',1),('y',2),('g',3),('b',4),('v',5)]);//r,v,b,g,y,o
    let mut file = File::open("filez.txt").unwrap();
    //let data_bytes = fs::read("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    //let mut listz=contents.char_indices();
    let mut unsorted_letter:Vec<char>=contents.chars().collect();
    println!("{:?}",unsorted_letter.pop());//removes special chars
    println!("{:?}",unsorted_letter.pop());
    unsorted_letter.sort_by(|a,b| hashh.get(b).unwrap().cmp(hashh.get(a).unwrap()));//comment out this line for part 1
    let sorted:String;
    sorted=unsorted_letter.into_iter().collect();
    let listz=sorted.char_indices();
    let mut distance:i16=0;
    let mut current:char='r';
    let horse=Arc::new(hashh);
    for i in listz
    {
        let hosh=horse.clone();
        let letter=i.1;
        if i.0==contents.len()-2
        {
            break;
        }
        let temp=travel_to(current, letter, &hosh);
        //println!("travel: {}, from {}, to {}",temp,current,letter);
        distance+=temp;
        current=letter;
        //travel to char
    }
    distance+=1;//accounts for starting at v, (-5 for first char, +6 for extra r on last)
    println!("travelled: {}",distance);
}

                //start index of array
fn travel_to(start:char,end:char,hashh:&HashMap<char,i16>)->i16
{
    let current=hashh.get(&start).unwrap();
    let next=hashh.get(&end).unwrap();
    let mut output=next-current;
    if output<1//0-5=-5  2-5=-3
    {
        output+=6;//5-0=5 ,6-2=4
    }
    return output;
}
