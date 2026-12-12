use std::{ clone, collections::{HashMap, HashSet}, fs::File, io::Read, sync::Arc};

#[derive(Clone)]
struct tile{
    y:u16,
    x:u16,
    gcost:u16,//from start
    hcost:u16,//tot
    fcost:u16,//total cost
    camefrom:Box<Option<tile>>
}

fn main() {
    println!("Hello, world!");
    let mut file = File::open("filez.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let linez:Vec<&str>=contents.split("\r\n").collect();


    let mut regions:Vec<Vec<Vec<u8>>>=Vec::new();
    let mut map:Vec<Vec<u8>>=Vec::new();
    let mut start_ends:Vec<Vec<(u16,u16)>>=Vec::new();
    let mut star_end:Vec<(u16,u16)>=Vec::new();
    let mut y2=0;
    println!("length: {}",linez.len());
    for y in 0..linez.len()
    {
        let line:Vec<char>=linez[y].chars().collect();
        if line.len()==0
        {
            regions.push(map);
            map=Vec::new();
            y2=0;
            start_ends.push(star_end);
            star_end=Vec::new();
        }
        let mut row:Vec<u8>=Vec::new();
        for x in 0..line.len()
        {
            let character=line[x];
            match character {
                '#'=>{
                    row.push(0);//wall
                }
                '.'=>{
                    row.push(1);//path
                }
                'S'=>{
                    row.push(5);//end
                    star_end.push((y2 as u16,x as u16));
                }
                '@'=>{
                    row.push(2);//path/start
                    star_end.push((y2 as u16,x as u16));
                }
                _=>{
                    println!("fail, {}",character);
                    row.push(0b1111);
                }
            }
        }
        y2+=1;
        map.push(row);
    }
    regions.push(map);
    start_ends.push(star_end);
    
    // let mut totalsteps=1;
    // for reg in 0..regions.len()
    // {
    //     let map=&regions[reg];
    //     println!("map: {:?}",map.len());
    //     let set=&start_ends[reg];
    //     let mut regtotal=0;
    //     for pair in 0..set.len()/2
    //     {
    //         let starend=get_pair(set, pair);
    //         let len= astar(map, starend[0], starend[1]).0 as u64;
    //         regtotal+=len;
    //         println!("search pair {:?},{:?} , length: {}",starend[0],starend[1],len);
    //     }
    //     println!("region total: {:?}",regtotal);
    //     totalsteps*=regtotal;
    // }

    // println!("total mult steps: {}",totalsteps);//62361600 too low

    //let pair=get_pair(&start_ends[0], 1);
    //println!("pari {:?}  , {:?} ",pair[0],pair[1]);
    //let steps=astar(&regions[0], pair[0], pair[1]);
    //println!("took {} steps",steps);
    let buttons=singlecontroler(&regions[0], &start_ends[0]);
    println!("took: {} buttons",buttons);
    println!("reigons count: {}",regions.len());

}



fn astar(map:&Vec<Vec<u8>>,start:(u16,u16),end:(u16,u16))->(u16,Vec<u8>)//target?
{
    //openset, closedset
    let mut openset:HashMap<(u16,u16),tile>=HashMap::new();
    let mut closedset:HashSet<(u16,u16)>=HashSet::new();

    let first=tile {y:start.0,x:start.1,gcost: 0,hcost:getdist(start,end), fcost:getdist(start,end),camefrom:Box::new(None)};
    openset.insert(start, first);
    while openset.len()>0 {
        let current=&get_lowest(&mut openset);
        closedset.insert((current.y,current.x));
        for i in -1..2
        {
            for j in -1..2
            {
                if (i==0||j==0)&&i!=j
                {
                    let location=((current.y as i32 +i)as u16,(current.x as i32+j) as u16);
                    let connected=map[location.0 as usize][location.1 as usize];
                    if connected==1
                    {
                        if closedset.contains(&location)
                        {
                            continue;
                        }
                        let currenttemp=current.clone();
                        let temp=&tile { y: (location.0), x: (location.1), gcost: (1000), hcost: getdist(location, end), fcost: (2000), camefrom: (Box::new(Some(currenttemp))) };
                        let mut connectedtile=openset.get(&location).get_or_insert(temp).clone();
                        let tempgcost=current.gcost+1;
                        if tempgcost<connectedtile.gcost
                        {
                            connectedtile.gcost=tempgcost;
                            connectedtile.fcost=tempgcost+getdist((connectedtile.y,connectedtile.x), end);
                            openset.insert(location, connectedtile);
                        }
                    }
                    else if connected==5 {
                        //end
                        return goback(current.clone());
                    }
                }
            }
        }
    }
    return (0,Vec::new());
}

fn getdist(loc:(u16,u16),to:(u16,u16))->u16
{
    return (to.0-loc.0) + (to.1-loc.1);
}

fn get_lowest(openset:&mut HashMap<(u16,u16),tile>)->tile
{
    let min=openset.values().min_by(|a,b| a.fcost.cmp(&b.fcost) ).unwrap();
    let mintile=openset.remove(&(min.y,min.x)).unwrap();
    return mintile;
}

fn goback(mut tile:tile)->(u16,Vec<u8>)
{
    let mut length=0;
    let end=false;
    let mut path:Vec<u8>=Vec::new();
    while end==false {
        match *tile.camefrom.clone() {
            Some(temp)=>{
                let offset=(tile.y as i16-temp.y as i16,tile.x as i16-temp.x as i16);
                match offset {
                    (-1,0)=>{
                        //path.push();
                        path.push(0);//up
                    }
                    (0,-1)=>{
                        path.push(1);//l
                    }
                    (1,0)=>{
                        path.push(2);//down
                    }
                    (0,1)=>{
                        path.push(3);//r
                    }
                    _=>{}
                }
                tile=temp;
                length+=1;
            }
            None=>{
                //path=path.reverse();
                return (length+1,path);
            }
        }
    }
    return (length+1,path);
}

fn get_pair(set:&Vec<(u16,u16)>,index:usize)->Vec<(u16,u16)>
{
    let var1=set[index];
    let var2=set[(set.len()/2)+index];
    let combined:Vec<(u16,u16)>=Vec::from([var1,var2]);
    return combined;
}

fn singlecontroler(map:&Vec<Vec<u8>>,start:&Vec<(u16,u16)>)->usize
{
    //get path for each, in form of action
    let player_pos: Vec<(u16, u16)>=start.get(0..(start.len()/2)).unwrap().to_vec();
    println!("star: {:?}",player_pos);
    let mut players_start:Vec<((u16, u16),Vec<u8>,Vec<u8>)>=Vec::new();
    for player in 0..player_pos.len()
    {
        let mut player_start_state:((u16, u16),Vec<u8>,Vec<u8>)=((0,0),Vec::new(),Vec::new());
        player_start_state.0=player_pos[player];
        //get path
        let pair =get_pair(start, player);
        let path=astar(map, pair[0], pair[1]).1;
        println!("path: {:?}",path);
        player_start_state.1=path;
        player_start_state.2=Vec::new();
        players_start.push(player_start_state);
    }

    //bfs                   moves       pos        path     offset
    let mut found:HashMap<Vec<u8>,Vec<((u16, u16),Vec<u8>,Vec<u8>)>>=HashMap::new();
    //start with first action , fo through all, reset with new depth
    let mut path_queue:Vec<Vec<u8>>=Vec::new();
    let start2:Vec<u8>=Vec::from([2]);
    path_queue.push(start2);
    let start2:Vec<u8>=Vec::from([2]);
    found.insert(start2, players_start);

    while (&path_queue).len()!=0
    {
        let start_path:Vec<u8>=path_queue.remove(0);
        for action in 0..4
        {
            //load savestate
            let mut path=start_path.to_owned().clone();
            let inverseaction=(action+2)%4;
            if path[path.len()-1]==inverseaction//if inverse skip
            {
                continue;
            }
            let mut loaded_state=found.get(&start_path).unwrap().clone();

            let movement;
            match action {
                0=>{
                    movement=(-1,0);//up
                    path.push(action);
                }
                1=>{
                    movement=(0,-1);//left
                    path.push(action);
                }
                2=>{
                    movement=(1,0);
                    path.push(action);
                }
                3=>{
                    movement=(0,1);
                    path.push(action);
                }
                _=>{movement=(0,0)}
            }
            //println!("path: {:?}",path);
            let mut help=false;
            for player in 0..player_pos.len()
            {
                let robit=(loaded_state[player].0.0 as i32+movement.0,loaded_state[player].0.1 as i32+movement.1);

                if map[robit.0 as usize][robit.1 as usize]==0//null
                {
                    //null
                }
                else {
                    if loaded_state[player].2.len()>0//offset
                    {
                        // if player==1
                        // {
                        //     println!("action: {:?} , offset: {:?} , actionflip: {:?} , path: {:?}",action,loaded_state[player].2,(action+2)%4,loaded_state[player].1);
                        // }
                        //let inverseaction=(action+2)%4;
                        if action==loaded_state[player].2[loaded_state[player].2.len()-1]
                        {
                            // if player==1
                            // {
                            //     println!("action: {:?} , offset: {:?} , actionflip: {:?} , path: {:?}",action,loaded_state[player].2,(action+2)%4,loaded_state[player].1);
                            // }
                            help=true;
                            break;
                        }        
                    }
                    else if loaded_state[player].1.len()>0
                    {
                        if action==loaded_state[player].1[loaded_state[player].1.len()-1]
                        {
                            help=true;
                            break;
                        }
                    }
                }
            }
            if !help{
                continue;
            }
            //println!("helped: {:?}",path);
            let mut finished=0;
            for player in 0..player_pos.len()
            {
                let robit=((loaded_state[player].0.0 as i32+movement.0) as u16,(loaded_state[player].0.1 as i32+movement.1) as u16);

                if map[robit.0 as usize][robit.1 as usize]==0//null
                {
                    //null
                    //println!("wall");
                }
                else {
                    loaded_state[player].0=robit;
                    //let inverseaction=(action+2)%4;
                    if loaded_state[player].2.len()>0//if offest is true
                    {
                        if action==(loaded_state[player].2[loaded_state[player].2.len()-1])
                        {
                            loaded_state[player].2.pop();
                        }
                        else {
                            loaded_state[player].2.push(inverseaction);
                        }        
                    }
                    else if loaded_state[player].1.len()>0//then player
                    {
                        //println!("{:?}",loaded_state[player].1);
                        if action==loaded_state[player].1[loaded_state[player].1.len()-1]
                        {
                            loaded_state[player].1.pop();
                        }
                        else {//then add to offset
                            loaded_state[player].2.push(inverseaction);
                        }
                    }
                    else {//then add to offset
                        loaded_state[player].2.push(inverseaction);
                        //println!("added offset:{}",loaded_state[player].2[loaded_state[player].2.len()-1]);
                    }
                }
                if map[loaded_state[player].0.0 as usize][loaded_state[player].0.1 as usize]==5
                {
                    finished+=1;
                }
            }
            if loaded_state[1].0.0==7
            {
                println!("players at {:?},{:?},{:?},{:?}  path length: {}",loaded_state[0].0,loaded_state[1].0,loaded_state[2].0,loaded_state[3].0,path.len())
            }
            if path.len()>18
            {
                println!("path: {:?}",path);
                //let backup=found.get()
            }
            //let mut finished=true;
            // for player in 0..player_pos.len()
            // {
            //     if loaded_state[player].0!=start[player+player_pos.len()]
            //     {
            //         if player==1
            //         {
            //             println!("at {:?}, to {:?}",loaded_state[player].0,start[player+player_pos.len()]);
            //         }
            //         finished=false;
            //         break;
            //     }
            //     //println!("made it");
            // }
            if finished==player_pos.len()
            {
                println!("{}",player_pos.len());
                return path.len();
            }
            path_queue.push(path.clone());
            found.insert(path, loaded_state);

        }
    }
    return 0;
}