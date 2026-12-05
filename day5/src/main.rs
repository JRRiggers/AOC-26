use std::{ char::REPLACEMENT_CHARACTER, collections::{HashMap, HashSet, hash_set}, fs::File, io::Read, sync::Arc};

fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    type myfunc=fn(&mut u32,u32,u32)->u32;
    //let opperation:HashMap<char,myfunc> =HashMap::from([('r',add),('o',mult),('y',div),('g',back),('b',replace),('v',oct)]);//r,v,b,g,y,o
    let mut function:Vec<(myfunc,u32,u32,&str)>=Vec::new();
    //let data_bytes = fs::read("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let linez:Vec<&str>=contents.split(" ").collect();

    let fadd:myfunc=add;
    let fmult:myfunc = mult;
    let fdiv:myfunc=div;
    let fback:myfunc=back;
    let frep:myfunc=replace;
    let foct:myfunc=oct;

    for i in 0..linez.len()
    {
        let line:Vec<char>=linez[i].chars().collect();
        let mut num1=0;
        let mut num2=0;
        let funct:myfunc;
        match line[1] {
            '/'=>{
                funct=fdiv;
                num1=line[2].to_digit(10).unwrap();
                println!("div,{}",num1);
            }
            '*'=>{
                funct=fmult;
                num1=line[2].to_digit(10).unwrap();
                println!("mult,{}",num1);
            }
            'b'=>{
                funct=fback;
                println!("back");
            }
            'o'=>{
                funct=foct;
                println!("oct");
            }
            _=>{
                num1=line[1].to_digit(10).unwrap();
                match line[2] {
                    '-'=>{
                        funct=frep;
                        num2=line[4].to_digit(10).unwrap();
                        println!("rep,{}",num1);
                    }
                    _=>{
                        funct=fadd;
                        println!("add,{}",num1);
                    }
                }
            }
        }
        //add entry
        function.push((funct,num1,num2,linez[i]));
    }
    let mut found_num:HashSet<u32>=HashSet::new();
    let mut queue:Vec<u32>=Vec::new();


    for i in 0..function.len()
    {
        let mut value=0;
        let func=function[i];
        if func.0==fadd
        {

        }
        else if std::ptr::fn_addr_eq(func.0, frep){
            if func.1!=0
            {
                continue;
            }
        }
        else {
            continue;
        }
        println!("func: {:?}",func.0);
        value=func.0(&mut value,func.1,func.2);
        if found_num.contains(&value)
        {
            continue;
        }
        else {
            queue.push(value);
        }
        found_num.insert(value);
        //let temp1=value;

        //part 1

        // for j in 0..function.len()
        // {
        //     let func=function[j];
        //     value=func.0(&mut value,func.1,func.2);
        //     found_num.insert(value);
        //     let temp=value;
        //     println!("start: {} at {}",value,func.3);
        //     for k in 0..function.len()
        //     {
        //         let func=function[k];
        //         value=func.0(&mut value,func.1,func.2);
        //         found_num.insert(value);
        //         println!("found {} at {}",value ,func.3);
        //         value=temp;
        //     }
        //     value=temp1;
        // }


    }

    //part 2
    println!("{:?}",queue);
    while queue.len()!=0 {
        let snap=queue.pop().unwrap();
        //println!("queue contains: {:?}",queue);
        for i in 0..function.len()
        {
            let mut value=snap;
            let func=function[i];
            value=func.0(&mut value,func.1,func.2);
            if get_digits(&value).len()>4
            {
                continue;
            }

            if found_num.contains(&value)
            {
                continue;
            }
            else {
                queue.push(value);
                found_num.insert(value);
                println!("found {} at {}",value ,func.3);
            }
        }
    }

    let sum:u32=found_num.iter().sum();
    println!("{:?}",found_num);
    println!("total: {}, num count: {}",sum,found_num.len());

}


fn add(origin:&mut u32,num:u32,num2:u32)->u32
{
    *origin*=10;
    *origin+=num;
    return *origin;
}

fn mult(origin:&mut u32,num:u32,num2:u32)->u32
{
    *origin*=num;
    return *origin;
}

fn div(origin:&mut u32,num:u32,num2:u32)->u32
{
    *origin/=num;
    return *origin;
}

fn back(origin:&mut u32,num:u32,num2:u32)->u32
{
    *origin/=10;
    return *origin;
}

fn replace(origin:&mut u32,num:u32,num2:u32)->u32
{
    let mut resultz:u32=0;
    let digitz=get_digits(origin);
    for i in 0..digitz.len()
    {
        let mut digit=digitz[i];
        if digit==num
        {
            digit=num2;
        }
        resultz*=10;
        resultz+=digit;
    }
    return resultz;
}

fn oct(origin:&mut u32,num:u32,num2:u32)->u32
{
    let mut resultz:Vec<u32>=Vec::new();
    let mut complete=true;
    while complete {
        resultz.push(*origin%8);
        *origin/=8;
        if *origin==0
        {
            complete=false;
        }
    }
    if resultz.len()>4
    {
        return *origin;
    }
    let mut resul:u32=0;
    for i in 0..resultz.len()
    {
        let digit=resultz.pop().unwrap();
        resul= add(&mut resul, digit, 0);
    }
    return resul;
}

fn get_digits(n: &u32) -> Vec<u32> {
    return n.to_string()
        .chars()
        .map(|c| c.to_digit(10).unwrap())
        .collect();
}

