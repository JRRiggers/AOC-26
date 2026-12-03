use std::{collections::HashMap, fs::File, io::Read, sync::Arc};

fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    //let data_bytes = fs::read("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let mut letter:Vec<&str>=contents.split("\n").collect();
    let mut map: Vec<Vec<bool>>=Vec::new();
    for i in 0..letter.len()
    {
        //println!("{}",letter[i]);
        let mut layer:Vec<bool> =Vec::new();
        let line=letter[i].chars();
        for j in line
        {
            //println!("{}",j);
            if j=='#'
            {
                layer.push(true);
            }
            else {
                layer.push(false);
            }
        }
        map.push(layer);
    }
    //2d array of map
    let mut squares=0;
    for x in 0..map.len()
    {
        let current_row=&map[x];
        for y in 0..current_row.len()
        {
            let current=current_row[y];
            if current
            {
                squares+=find_square(&map, current_row, x, y);
            }

        }
    }
    println!("found {} squares",squares);

    //find tree, go down until tree, go left until tree, if down+right =tree is square
}


fn find_square(map: &Vec<Vec<bool>>,row:&Vec<bool>,x:usize,y:usize)-> i32
{
    let mut total=0;
    for i in x+1..map.len() {//inc x
        //for all true find long
        //straight 
        let j=i-x;
        if map[i][y]//remember square same length
        {
            if y+j>=row.len()
            {
                continue;
            }
            if row[y+j]
            {
                if map[i][y+j]
                {
                    total+=1;
                }
            }
        }
    }
    for j in 0..map.len()
    {
        //diagonal, i is length
        for lengthy in 1..j//always go at top, needs to read 90 degrees 
        {
            let lengthx=j.abs_diff(lengthy);
            if y<lengthy
            {
                break;
            }
            if x+lengthx>=map.len()
            {
                continue;
            }
            if map[x+lengthx][y-lengthy]//right down
            {
                if map[x+lengthx][y-lengthy]
                {
                    if x+lengthx<lengthy||y<lengthy+lengthx
                    {
                        continue;
                    }
                    if map[x+lengthx-lengthy][y-lengthy-lengthx]//left down,from
                    {
                        if x<lengthy||y<lengthx
                        {
                            continue;
                        }
                        if map[x-lengthy][y-lengthx]//left up
                        {
                            total+=1;
                        }
                    }
                }
            }
        }
    }
    return total;
}