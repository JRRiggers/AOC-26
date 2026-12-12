use core::num;
use std::{ clone, collections::{HashMap, HashSet}, fs::File, io::Read, sync::Arc};

type myfunc=fn(i64,i64)->i64;
type myif=fn(i64,i64)->bool;
fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let mut linez:Vec<&str>=contents.split("\r\n").collect();
    linez.reverse();
    let mut variables:HashMap<&str,i64>=HashMap::new();
    let mut locations:HashSet<i64>=HashSet::new();

    variables.insert("acc", 2026);
    locations.insert(2026);
    //ends at 2026,
    //perform +/- as normal, on if split timeline, 
    for i in 0..linez.len()
    {
        let line:Vec<&str>=linez[i].split(" ").collect();
        let var=line[0];
        let var1=line[2];
        let opperationtemp:Vec<char>=line[3].chars().collect();
        let opperation:myfunc;
        match opperationtemp[0] {//p2 flip opperations
            '+'=>{
                opperation=sub;
            }
            '-'=>{
                opperation=add;
            }
            _=>{opperation=bad2;}
        }
        println!("index: {}",i);
        let var2=line[4];
        //let mut perform=true;
        let mut option:Option<(myif,&str)>=None;
        if line.len()>5//p2 doesnt care what it is only that the timeline is split, so for all opperation+x if condition is met after add
        {
            //let var3=line[6];
            let opperationtemp:Vec<char>=line[7].chars().collect();
            let opperation2:myif;
            match opperationtemp[0] {
                '<'=>{
                    opperation2=iflt
                }
                '>'=>{
                    opperation2=ifgt;
                }
                _=>{opperation2=bad;}
            }
            let var4=line[8];
            // let num1;
            // let num2;
            // if var==var3
            // {
            //     num2= getints(line[8]);
            //     num1=*variables.get(var).unwrap();
            // }
            // else {
            //     num1=getints(line[6]);
            //     num2=*variables.get(var).unwrap();
            // }
            option=Some((opperation2,var4));
            //perform=opperation2(var3,var4);
        }

        match option {
            Some(x)=>
            {
                



                //if current doesnt pass, split
                //if current+opperation pass add
                let mut num3;
                let num4=getints(x.1);//- all on it, skips x=x+y, location is new location
                let mut num1=0;
                let mut num2=0;
                if var==var1
                {
                    num2=getints(var2);
                }
                else {
                    num1=getints(var1);
                }
                //p1
                // let current=*variables.get("acc").unwrap();
                // if x.0(current,num4)
                // {
                //     let answer;
                //     if var==var1
                //     {
                //         answer=opperation(current,num2);
                //     }
                //     else {
                //         answer=opperation(num1,current);
                //     }
                //     variables.insert("acc", answer);
                // }


                let mut addvalues:HashSet<i64>=HashSet::new();//store as ranges, + moves min/max , </> 
                let mut remvalues:HashSet<i64>=HashSet::new();
                for value in &locations
                {
                    num3=*value;

                    if var==var1
                    {
                        num1=*value;
                    }
                    else {
                        num2=-*value;
                    }
                    let split=x.0(num3,num4);//if default passes, requires pass on opperation
                    if split
                    {
                        //addvalues.insert(*value);//
                        //println!("split fail: {}",num3);
                        remvalues.insert(*value);
                    }

                    let afterop=opperation(num1,num2);//if this is true
                    num3=afterop;
                    let split2=x.0(num3,num4);//add this
                    //println!("{},{}",num3,num4);
                    if split2
                    {
                        addvalues.insert(afterop);
                    }
                    //splot2
                    //  split
                    //   0  1
                    // 0 1  0       //value             0
                    // 1 2  1       //value+after    after
                                    //remove value, then insert
                                    
                }
                //let temp=remvalues.iter().map(|f|locations.remove(f));
                for temp in remvalues
                {
                    locations.remove(&temp);
                }
                locations.extend(addvalues);

            }
            None=>{
                //opperation as normal
                
                let num1;
                let num2;
                if var==var1
                {
                    num2=getints(var2);

                    locations=locations.iter().map(|&l|opperation(l,num2)).collect();


                    //num1=*variables.get(var).unwrap();
                }
                else {
                    //num2=*variables.get(var).unwrap();
                    num1=getints(var1);
                    locations=locations.iter().map(|&l|opperation(num1,-l)).collect();
                }
            }
        }
        //println!("values: {:?}",locations);

        //println!("")
    }
    println!("acc: {}",variables.get("acc").unwrap());
    println!("acc: {}",locations.len());
    println!("sample: {:?}",locations);

}

fn add(num1:i64,num2:i64)->i64
{
    return num1+num2;
}

fn sub(num1:i64,num2:i64)->i64
{
    return num1-num2;
}

fn ifgt(num1:i64,num2:i64)->bool
{
    return num1>num2;
}

fn iflt(num1:i64,num2:i64)->bool
{
    return num1<num2;
}

fn getints(string:&str)->i64
{
    println!("{:?}",string);
    return string.trim().parse::<i64>().unwrap()
}

fn bad(num1:i64,num2:i64)->bool
{
    panic!();
    return false;
}

fn bad2(num1:i64,num2:i64)->i64
{
    panic!();
    return 0;
}