use std::fs::File;
use std::io::prelude::*;
use std::vec;



//const list:[u16;3]=[2,4,3];

fn main() {
    println!("Hello, world!");
    //read file into vec
    let mut file = File::open("filez.txt").unwrap();
    //let data_bytes = fs::read("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let mut letter:Vec<&str>=contents.split("\n").collect();
    let mut numbers:Vec<i32>=Vec::new();
    for i in 0..letter.len()
    {
        //println!("{}",letter[i]);
        let x=letter[i].trim().parse::<i32>().unwrap();
        numbers.push(x);
    }

    //sort
    numbers.sort();
    let mut top:[(i32,u16);3]=[(0,0),(0,0),(0,0)];
    let mut bottom:[(i32,u16);3]=[(5000,5000),(5000,5000),(5000,5000)];
    //go along counting top 3 runs
    let mut run_length=0;
    let mut last_num=0;
    let mut min=0;
    for i in 0..numbers.len() {
        if last_num!=numbers[i]//diff run
        {
            //println!("new run");
            top=bubble(top);
            bottom=bubble(bottom);
            if run_length>top[0].1
            {
                top[0]=(last_num,run_length);
                
            }
            if run_length<bottom[2].1&&run_length!=0
            {
                bottom[2]=(last_num,run_length);
                
            }
            run_length=0;
        }
        run_length+=1;
        last_num=numbers[i];
    }

    println!("{:?}",top);
    println!("{:?}",bottom);
    let total=top[0].0*top[1].0*top[2].0;
    let totalbot=bottom[0].0*bottom[1].0*bottom[2].0;
    println!("top: {}, bottom: {}",total,totalbot);

}


fn bubble(mut vector:[(i32,u16);3] )->[(i32,u16);3]
{
    for i in 0..vector.len()-1 {
        if vector[i].1>vector[i+1].1
        {
            let temp=vector[i+1];
            vector[i+1]=vector[i];
            vector[i]=temp;
        }
    }
    return  vector;
}