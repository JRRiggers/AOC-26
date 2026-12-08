use std::{ collections::{HashMap, HashSet}, fs::File, io::Read, str, sync::Arc};
type myfunc=fn((i32,i32),(i32,i32))->(i32,i32);
fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let linez:Vec<&str>=contents.split("\n").collect();
    //type myfunc=fn((i32,i32),(i32,i32))->(i32,i32);
    let mut recipe:HashMap<&str,Vec<(myfunc,&str,String)>>=HashMap::new();
    let mut known:HashMap<String,(i32,i32)>=HashMap::new();
    let mut recipe_rev:HashMap<&str,Vec<(myfunc,&str,String)>>=HashMap::new();
    for i in 0..linez.len()
    {
        let line:Vec<&str>=linez[i].trim().split(" ").collect();
        let key:&str;
        if line[0]=="SHOVEL"
        {
            //target
            key=line[0];
        }
        else {
            //key
            key=line[0];
        }
        let key1;
        let key2;
        let function:myfunc;
        let temp=key.to_owned();
        let lower=temp.to_ascii_lowercase().clone();
        let lowest=lower.clone();
        match line[2] {
            "between"=>{
                key1=line[3];
                key2=line[5];
                let rev_func:myfunc=between_rev;
                let recipe=(rev_func,line[5],key.to_owned());
                recipe_rev.entry(key1).or_insert(Vec::new());//circle
                recipe_rev.entry(key1).and_modify(|x|x.push(recipe));
                //x.push(recipe);
                
                let recipe=(rev_func,key1,temp);
                recipe_rev.entry(line[5]).or_insert(Vec::new());//circle
                recipe_rev.entry(line[5]).and_modify(|x|x.push(recipe));
                println!("len: {}",recipe_rev.get(key1).unwrap().len());
                function=between;
                //x.push(recipe);

                //println!("length: {}",x.len());
                //recipe_rev.insert(key2, (function,temp,key1.to_owned()));
            }
            "at"=>{
                let offset=getints(line[3].split(",").collect());//pos=offset
                known.insert(key.to_owned(), offset);
                continue;
            }
            _=>{
                //offset
                let offset=getints(line[2].split(",").collect());//pos=offset+key1
                
                known.insert(lower.clone(), offset);
                key2=&lowest;
                key1=line[4];
                let rev:myfunc=to;
                let recipe=(rev,key,key2.to_owned());
                recipe_rev.entry(key1).or_insert(Vec::new());//circle
                recipe_rev.entry(key1).and_modify(|x|x.push(recipe));
                //x.push(recipe);
                function=from;
                //recipe_rev.insert(key1, (function,key,key2.to_owned()));
                
            }
        }
        let rep=(function,key1,key2.to_owned());
        recipe.entry(key).or_insert(Vec::new());
        recipe.entry(key).and_modify(|x|x.push(rep));
        if recipe.get(key).unwrap().len()>2
        {
            println!("big");
        }

        //recipe_rev.insert(k, v)
        //store args

    }

    //println!("{:?}",recipe);
    let mut history:HashMap<String,usize>=HashMap::new();
    let shovel_loc=get_value("SHOVEL", &mut known, &recipe,&recipe_rev,&mut history,"SHOVEL");
    //WJB is -262,-301 from X
    println!("Shovel at: {},{}",shovel_loc.0,shovel_loc.1);
    println!("known length: {}",recipe_rev.len());
    let xloc=get_value("X", &mut known, &recipe,&recipe_rev,&mut history,"X");
    println!("X at :{},{}",xloc.0,xloc.1);//420683,443586   , 8588,9526   , 18565,18911  





    //find path, some might be dead ends
}

fn get_value(target:&str,mut known:&mut HashMap<String,(i32,i32)>, map:  &HashMap<&str,Vec<(myfunc,&str,String)>>,rev:  &HashMap<&str,Vec<(myfunc,&str,String)>>,mut prev_vec:&mut HashMap<String,usize>,prev:&str)->(i32,i32)
{
    let val=known.get(target);//if located then continue
    match val {
        Some(found)=>
        {
            return *found;
        }
        None=>{
            //peform opperation
            println!("target: {}",target);
            let all=map.get(target);//
            //prev_vec.entry(target.to_owned()).and_modify(|z|*z+=1);
            prev_vec.entry(target.to_owned()).or_insert(0);
            let times_visited=*prev_vec.get(target).unwrap();
            match all {
                Some(all)=>
                {            
                    if all.len()>times_visited
                    {
                        for i in times_visited..all.len()
                        {
                            let recipe=&all[i];
                            prev_vec.entry(target.to_owned()).and_modify(|z|*z+=1);//skip to avoid loop
                            if prev==recipe.1||prev==recipe.2
                            {
                                continue;
                            }
                            let val1=get_value(recipe.1, &mut known,map,rev,&mut prev_vec,target);
                            let val2=get_value(&recipe.2,&mut known,map,rev,&mut prev_vec,target);
                            let value=recipe.0(val1,val2);
                            if value!=(0,0)
                            {
                                known.insert(target.to_owned(), value);
                                return value;
                            }
                        }
                    }
                    //non found
                    let backup=rev.get(target);
                    match backup {
                        Some(backup_vec)=>
                        {
                            for i in 0..backup_vec.len()
                            {
                                //println!("{},{},{i}",times_visited,backup_vec.len());
                                let recipe=&backup_vec[i];
                                prev_vec.entry(target.to_owned()).and_modify(|z|*z+=1);//skip to avoid loop
                                if prev==recipe.1||prev==recipe.2
                                {
                                    continue;
                                }
                                let val1=get_value(recipe.1, &mut known,map,rev,&mut prev_vec,target);
                                let val2=get_value(&recipe.2,&mut known,map,rev,&mut prev_vec,target);
                                let value=recipe.0(val1,val2);
                                if value!=(0,0)
                                {
                                    known.insert(target.to_owned(), value);
                                    return value;
                                }
                            }

                        }
                        None=>{
                            //return (0,0);
                        }
                    }
                    println!("piss");
                    known.insert(target.to_owned(), (0,0));
                    return (0,0);

                    // if all.len()>times_visited
                    // {
                    //     let recipe=&all[all.len()-1-times_visited];

                    //     let val1=get_value(recipe.1, &mut known,map,rev,&mut prev_vec,target);
                    //     let val2=get_value(&recipe.2,&mut known,map,rev,&mut prev_vec,target);
                    //     let value=recipe.0(val1,val2);
                    //     if value==(0,0)
                    //     {
                    //         println!("Piss");

                    //     }
                    //     known.insert(target.to_owned(), value);
                    //     return value;
                    // }
                    // else {//fallback on rev
                    //     println!("target: {}, visited: {}",target,times_visited);
                    //     let var=rev.get(target).unwrap();
                    //     let mut recipe=&var[var.len()-1-times_visited+all.len()];
                    //     if prev==recipe.1||prev==recipe.2
                    //     {
                    //         prev_vec.entry(target.to_owned()).and_modify(|z|*z+=1);//skip to avoid loop
                    //         recipe=&var[var.len()-1-times_visited+all.len()-1];
                    //     }

                    //     let val1=get_value(recipe.1, &mut known,map,rev,&mut prev_vec,target);
                    //     let val2=get_value(&recipe.2,&mut known,map,rev,&mut prev_vec,target);
                    //     let value=recipe.0(val1,val2);
                    //     if value==(0,0)
                    //     {
                    //         println!("Piss");

                    //     }
                    //     known.insert(target.to_owned(), value);
                    //     return value;
                    // }
                    //return value;

                }
                None=>{
                    //reverse
                    let var=rev.get(target).unwrap();
                    for i in times_visited..var.len()//go through all of them, unless one is valid, (0,0) for invalid, if suspected between loop skip
                    {
                        let recipe=&var[i];
                        
                        prev_vec.entry(target.to_owned()).and_modify(|z|*z+=1);//skip to avoid loop
                        if prev==recipe.1||prev==recipe.2
                        {
                            continue;
                        }
                        let val1=get_value(recipe.1, &mut known,map,rev,&mut prev_vec,target);
                        let val2=get_value(&recipe.2,&mut known,map,rev,&mut prev_vec,target);
                        let value=recipe.0(val1,val2);
                        if value!=(0,0)
                        {
                            known.insert(target.to_owned(), value);
                            return value;
                        }
                    }
                    println!("piss");
                    known.insert(target.to_owned(), (0,0));
                    return (0,0);
                }
            }
        }
    }
}

fn getints(string:Vec<&str>)->(i32,i32)
{
    println!("{:?}",string);
    return (string[0].trim().parse::<i32>().unwrap(),string[1].trim().parse::<i32>().unwrap());
}

fn between(num1:(i32,i32),num2:(i32,i32))->(i32,i32)
{
    return ((num1.0+num2.0)/2,(num1.1+num2.1)/2);
}

fn between_rev(num1:(i32,i32),num2:(i32,i32))->(i32,i32)//last is middle
{
    let dif=((num1.0+num2.0)/2,(num1.1+num2.1)/2);
    if from(num2, dif)!=num1
    {
        return from(num2, dif);
    }
    else {
        return to(num2, dif);
    }
}

fn from(num1:(i32,i32),num2:(i32,i32))->(i32,i32)
{
    return (num1.0+num2.0,num1.1+num2.1);
}

fn to(num1:(i32,i32),num2:(i32,i32))->(i32,i32)
{
    return (num1.0-num2.0,num1.1-num2.1);
}