use std::{cmp::min, collections::HashMap, fs::File, io::Read, sync::Arc};

fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    let hashh:HashMap<char,i16> =HashMap::from([('r',0),('o',1),('y',2),('g',3),('b',4),('v',5)]);//r,v,b,g,y,o
    //let data_bytes = fs::read("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    contents=contents.replace("\n", "");
    contents=contents.replace("\r", "");//part 2
    let mut linez:Vec<&str>=contents.split("\n").collect();
    

    let mut total_instructions=0;
    for i in 0..linez.len()
    {
        let line=linez[i].chars();
        let mut max_instructions=0;
        let mut min_instructions=0;
        let mut patterns:Vec<Vec<char>>=Vec::new();//segments of circle
        let mut pattern:Vec<char>=Vec::new();//is circle
        let mut truepatt:Vec<char>=Vec::new();
        let mut colours:HashMap<char,i16> =HashMap::from([('r',0),('o',0),('y',0),('g',0),('b',0),('v',0)]);//r,v,b,g,y,o
        let mut last_char: char='?';
        let mut text:Vec<char> =line.collect();
        //let mut layer:Vec<&str> =
        let temp=text.pop().unwrap();
        if temp!='\r'
        {
            text.push(temp);
        }
        println!("text: {:?}",text);
        for i in 0..text.len()
        {

            let j=text[i];
            if colours.contains_key(&j)
            {
                if i==0
                {
                    truepatt.push(j);
                }
                colours.entry(j).and_modify(|letter|*letter+=1);
            }
            
        }
        max_instructions=text.len();
        let mut valid:Vec<char>=Vec::new();
        for pair in colours
        {
            if pair.1>0
            {
                min_instructions+=1;
                valid.push(pair.0);
            }
        }
        if min_instructions<2//if its only 1 colour its fine, or ?
        {
            total_instructions+=1;
            continue;
        }
        else if min_instructions==max_instructions {
            total_instructions+=min_instructions;
            continue;
        }


        let mut fail_state=false;
        let mut end=false;
        for i in min_instructions..text.len()
        {
            //i is length of pattern
            //allign into 2d array i lenght, modeled as 1d array so column*i+row
            //check
            pattern=Vec::new();
            for x in 0..i
            {
                let mut column_character:char='?';
                for y in 0..((text.len()/i)+1)
                {
                    let num=(y*(i))+x;
                    if num>=text.len()
                    {
                        if pattern.len()<x
                        {
                            pattern.push('?');
                        }
                        break;
                    }
                    let charater=text[num];
                    if charater=='?'
                    {
                        if y==(text.len()/i)
                        {
                            pattern.push('?');

                        }
                        continue;
                    }
                    else if column_character=='?' {
                        column_character=charater;
                        pattern.push(charater);
                    }
                    else if column_character==charater {
                        continue;
                    }
                    else 
                    {
                        //fail
                        fail_state=true;
                        break;
                    }
                }
                if fail_state
                {
                    break;
                }
                if x==i-1//end of row
                {
                    total_instructions+=i;//should end
                    end=true;
                }
            }
            fail_state=false;
            if end
            {
                println!("real: {:?}  test: {:?}, i: {}",text,pattern,i);
                break;
            }
            else if i==text.len()-1 {
                println!("no patt");
                total_instructions+=text.len();
                break;
            }

        }
        
        //add total instructions
    }
    println!("lines: {}",linez.len());
    println!("total patterns are: {}",total_instructions);

}

