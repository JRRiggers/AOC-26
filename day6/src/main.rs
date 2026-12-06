use std::{ collections::{HashMap, HashSet}, fs::File, io::Read, sync::Arc};

fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    //let opperation:HashMap<char,myfunc> =HashMap::from([('r',add),('o',mult),('y',div),('g',back),('b',replace),('v',oct)]);//r,v,b,g,y,o
    //let data_bytes = fs::read("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let linez:Vec<&str>=contents.split("\n").collect();

    let mut pieces:HashMap<u16,HashSet<u16>>=HashMap::new();
    for i in 0..linez.len()
    {
        let line=linez[i];
        let mut temp:Vec<&str>=line.split("-").collect();
        let id=temp[0].trim().parse::<u16>().unwrap();
        temp=temp[1].split(",").collect();
        //let mut connected:Vec<u16>=Vec::new();
        pieces.entry(id).or_insert(HashSet::new());
        for j in 0..temp.len()
        {
            //println!("{}",temp[j]);
            let num=temp[j].trim().parse::<u16>().unwrap();
            //connected.push(num);
            //let vex: Vec<u16>=Vec::new();
            pieces.entry(num).or_insert(HashSet::new());
            pieces.entry(num).and_modify(|x|_=x.insert(id));
            //find num add id
            
            pieces.entry(id).and_modify(|ve|_=ve.insert(num));
        }
    }

    let mut corner=0;
    let length=pieces.len().isqrt();
    let mut row:Vec<u16>=Vec::new();
    let mut square:Vec<Vec<u16>>=Vec::new();
    let mut accounted:HashSet<u16>=HashSet::new();
    for pair in &pieces
    {
        //find 1 corner then escape from that
        if pair.1.len()==2
        {
            row.push(*pair.0);
            accounted.insert(*pair.0);
            println!("corner,{}",length);
            break;
        }
    }
    //find any side
    //make jigsaw
    //find corner, only has 2 edges
    //find edge, all has 3 connections
    //go down
    for x in 0..length-1//first side
    {
        let find=pieces.get(&row[x]).unwrap();
        println!("{:?}",row[x]);
        let uncheckset=&(find-&accounted);
        if x==0
        {
            let item=uncheckset.iter().next().unwrap();
            accounted.insert(*item);
            row.push(*item);
            continue;
        }
        for i in uncheckset
        {
            
            let unchecked=pieces.get(i).unwrap();
            let uncheckedconnected=unchecked.len()-accounted.intersection(unchecked).count();
            println!("length: {:?},{}",uncheckedconnected,x);
            if uncheckedconnected<=2//correct entry
            {
                if uncheckedconnected==2//first can be any,
                {
                    //if unchecked//min of total set
                    accounted.insert(*i);
                    row.push(*i);
                }
                else if uncheckedconnected==1&&(x==length-2)//only if its last x or y
                {
                    accounted.insert(*i);
                    println!("leng {}",row.len());
                    row.push(*i);
                    println!("leng {}",row.len());
                    break;
                    //row.push();
                }
            }
        }
        //let item=uncheckset.iter().next().unwrap();
        
    }
    square.push(row);
    row=Vec::new();
    let mut special_values:HashMap<u16,(usize,usize)>=HashMap::new();
    let special_pos:HashMap<u16,(usize,usize)>=HashMap::from([(1,(4,27)),(2,(33,9)),(3,(9,36))]);
    for y in 0..length-1
    {
        //gets first entry from 
        for x in 0..length
        {
            let find=pieces.get(&square[y][x]).unwrap();
            let uncheckset=&(find-&accounted);
            let item=uncheckset.iter().next().unwrap();
            if *item==1||*item==2||*item==3||*item==2026
            {
                special_values.insert(*item, ((y+1),x));
                println!("found {} at {},{}",item,y+1,x);
            }
            accounted.insert(*item);
            row.push(*item);
        }
        square.push(row);
        row=Vec::new();
    }
    println!("middle item: {}",square[20][20]);
    //part 2, align 2 then mirror for 
    //x-20, y-26
    let mut test=*special_values.get(&2).unwrap();
    let mut target=*special_values.get(&2026).unwrap();
    println!("from to {},{}",test.0,test.1);
    if test==*special_pos.get(&2).unwrap()
    {
        println!("2026 at (x,y):{},{}",target.1+20,target.0+26);
    }
    test=flip(test,length);
    target=flip(target,length);
    println!("from to {},{}",test.0,test.1);
    if test==*special_pos.get(&2).unwrap()
    {
        println!("2026 at (x,y):{},{}",target.1+20,target.0+26);
    }
    for i in 0..4
    {
        test=rotate(test, 2);
        target=rotate(target, 2);
        if test==*special_pos.get(&2).unwrap()
        {
            println!("2026 at (x,y):{},{}",target.1+20,target.0+26);
        }
    }
    
}

fn rotate(pos:(usize,usize),max:usize)->(usize,usize)
{

    let rx=pos.1 as i32;
    let ry=pos.0 as i32;
    
    return ((20+(rx-20) )as usize ,(20-(ry-20) )as usize);
}

fn flip(mut test:(usize,usize),len:usize)->(usize,usize)
{
    let flip=test.0.abs_diff(len/2)*2;
    println!("diff: {}",len/2);
    if test.0>len/2
    {
        test.0-=flip;
    }
    else {
        test.0+=flip;
    }
    return test;
}