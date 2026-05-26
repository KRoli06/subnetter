use std::{io, net::Ipv4Addr, ptr::{addr_of, read}};



fn str_to_ipv4(ip_str: &str) -> Option<[u8;4]> {
    let mut built_ip : [u8;4] = [0;4];
    let mut octet_amount = 0;
    let mut current_length = 0;
    let mut start = 0;
    
    for (i, k) in ip_str.as_bytes().iter().enumerate(){
        if octet_amount>3 || current_length > 3 {
            return None;
        }
        if *k == b'.' || i == ip_str.len()-1 {
            let end = if *k == b'.' {i} else {i+1};
            match &ip_str[start..end].trim().parse::<u8>(){
                Ok(n) => {built_ip[octet_amount] = *n;},
                Err(_) => {return None;},
            }
            start = i+1;
            octet_amount += 1;
            current_length = 0;
        }else{
            current_length += 1;
        }
        
    }
    if(octet_amount<4){
        return None;
    }
    Some(built_ip)
}

fn cidr_to_mask(cidr: u8) -> Option<[u8;4]>{
    let mut remaining_bits = cidr;
    let mut built_mask = [0;4];
    if cidr<1 || cidr > 31 {
        return None;
    }
    for i in 0..4 {
        for k in (0..=7).rev(){
            if remaining_bits<1 {
                return Some(built_mask);
            }
            built_mask[i] = built_mask[i] | (1<<k);
            remaining_bits -= 1;
        }
    }
    Some(built_mask)
}



fn read() -> String{
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).expect("Couldn't read input stream.");
    buffer
}
fn read_i32() -> i32 {
    loop {
        match read().trim().parse::<i32>() {
            Ok(n) => {return n;},
            Err(_) => {println!("Invalid number given!")}
        }
    }    
}

fn required_bits(amount: u8) -> u8 {
    (amount as f64).log2().ceil() as u8
}

fn print_address(address: [u8;4]){
    for i in 0..3 {
        print!("{}.", address[i])
    }
    println!("{}", address[3]);
}


// subdivide to x amount of networks -> enter how many hosts x1, x2, x3 ... xn network should hold.





struct IpV4Address {
    address: [u8;4],
    cidr: u8,
    mask: [u8;4],
    subnets: Vec<IpV4Address>,
}
impl IpV4Address {
    fn new() -> IpV4Address {
        IpV4Address { 
            address: [0;4],
            cidr: 24,
            mask: [255,255,255,0],
            subnets: Vec::new(),
        }
    }
    fn new_with(address: [u8;4], cidr: u8) -> IpV4Address {
        IpV4Address { 
            address,
            cidr,
            mask: cidr_to_mask(cidr).expect("Couldn't convert cidr to mask."),
            subnets: Vec::new(),
        }
    }    
    fn read_in_address(&mut self){
        loop {
            println!("Enter an IpV4 address:");
            match str_to_ipv4(&read()){
                Some(n) => {self.address = n; break;},
                None => { println!("Invalid Ipv4 address given!"); continue},
            }
        };

    }
    fn read_in_mask(&mut self) {
        loop {
            println!("Enter the address's mask:");
            self.cidr = read_i32() as u8;
            if self.cidr < 1 || self.cidr > 31 {
                continue;
            }
            match cidr_to_mask(self.cidr) {
                Some(n) => {self.mask = n; break;},
                None => {println!("Enter a valid cidr! (1-31)");}
            }  
        };
    }
    fn new_from_input() -> IpV4Address {
        let mut address = IpV4Address::new();
        address.read_in_address();
        address.read_in_mask();
        address
    }
    fn print_address(&self){
        println!("{}.{}.{}.{}/{}", self.address[0], self.address[1], self.address[2], self.address[3], self.cidr);
    }
    fn get_network_address(&self) -> [u8;4] {
        let mut n_address = [0;4];
        // 11111111 11111111 11111111 00000000
        // 11101110 11010010 11010111 10010110 --> AND
        for i in 0..4 {
            n_address[i] = self.address[i] & self.mask[i];
        }
        n_address
    }
    fn get_broadcast_address(&self) -> [u8;4] {
        let mut broadcast = [0;4];
        for i in 0..4 {
            broadcast[i] = !self.mask[i] | self.address[i];
        }
        broadcast
    }

    fn get_host_capacity(&self) -> u16 {
        let mut capacity = 0;
        for i in 0..4 {
            capacity += !self.mask[i];
        }
        capacity as u16
    }
    fn subdivide(&mut self){
        println!("How many networks do you want:");
        let network_amount = read_i32() as u16;
        let mut remaining_hosts = self.get_host_capacity();
        for i in 0..network_amount {
            loop {
                println!("Network:{} Remaining hosts:{}(-2 for broadcast and network address) |\nEnter the amount of hosts needed:",i, remaining_hosts);
                let input = read_i32() as u16+2;
                if(remaining_hosts-input<network_amount-i+1 || input<0 || input > remaining_hosts){
                    println!("You don't have enough host bytes to allocate {}(+2) hosts here!", input-2);
                    continue;
                }
                remaining_hosts-input;
                let cidr = 32-required_bits(input as u8);
                let mut new_subnet = IpV4Address::new_with(self.address, cidr);
                self.subnets.push(new_subnet);

            }
        }

    }
}
 // 192.168.233.255
 // 11101110.11101011.11011101.00000000
 // /24
 // 11111111.11111111.11111111.00000000

 // 00000000.00000000.00000000.11111111
 // 11101110.11101011.11011101.0000000


fn main(){


}