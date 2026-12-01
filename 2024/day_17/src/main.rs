
//use std::iter::zip;
use std::fs;
use std::thread;

fn program_to_string(program: &Vec<i64>) -> String {
    let mut output = String::new();

    program.iter().for_each(|x| output += &(x.to_string() + ",") );

    output.pop();
    return output;
}

fn run_program(registers: &mut Vec<i64>, program: &Vec<i64>) -> String {

    let operand_combo = |op: i64, registers: &mut Vec<i64>| -> i64 {
        return match op {
            0 | 1 | 2 | 3 => op,
            _ => registers[ (op-4) as usize ]
        }
    };

    let mut output = String::from("");
    let mut point: usize = 0;
    let program_len = program.len();
    while point < program_len {

        let opcode = program[point];
        let operand = program[point+1];

        match opcode {
            0 => {
                let x = 2_i64.pow(operand_combo(operand, registers) as u32);
                if x == 0 {
                    return "".to_string();
                }
                registers[0] = registers[0] / x;
            },
            1 => {
                registers[1] = registers[1] ^ operand;
            },
            2 => {
                registers[1] = operand_combo(operand, registers) % 8;
            },
            3 => if registers[0] != 0 {
                point = operand as usize;
                continue;
            },
            4 => {
                registers[1] = registers[1] ^ registers[2]
            },
            5 => {
                output += &((operand_combo(operand, registers) % 8).to_string() + ",");
            },
            6 => {
                let x = 2_i64.pow(operand_combo(operand, registers) as u32);
                if x == 0 {
                    return "".to_string();
                }
                registers[1] = registers[0] / x;
            },
            7 => {
                let x = 2_i64.pow(operand_combo(operand, registers) as u32);
                if x == 0 {
                    return "".to_string();
                }
                registers[2] = registers[0] / x;
            },
            _ => {}
        };
        point += 2;
    };

    output.pop();
    return output;
}


fn get_value<'a>(s: &'a str) -> &'a str {
    s.split_once(": ").unwrap().1
}

fn part2_bruteforce(initial: i64, next: i64, program: Vec<i64>) {

    let mut registers: Vec<i64> = vec![0,0,0];
    let expected_output = program_to_string(&program);
    let mut output = run_program(&mut registers, &program);


    let mut initial_a = initial;
    while expected_output != output {
        registers[0] = initial_a; registers[1] = 0; registers[2] = 0;
        output = run_program( &mut registers, &program );
        initial_a += next;

        if initial_a % 20000000 == 0 {
            println!("{next}\t{initial_a}");
        }
    }

    println!("Part 2: {}", initial_a-1);
    panic!("DONE");
}

fn main() {

    let to_int = |s: &str| -> i64 {
        s.trim().parse::<i64>().unwrap()
    };
    let input = fs::read_to_string("input").unwrap();
    let (registers, program) = input.split_once("\n\n").unwrap();

    let mut registers = registers.lines().map(|x| to_int(get_value(x))).collect::<Vec<_>>();
    let program = get_value(program).split(",").map(|x| to_int(x)).collect::<Vec<_>>();

    // Look at how they massacred my boy
    //    let program = zip(program.iter().filter(|(a,_)| a % 2 == 0).map(|(_,b)| *b),
    //                      program.iter().filter(|(a,_)| a % 2 != 0).map(|(_,b)| *b))
    //                  .collect::<Vec<(i32,i32)>>();

    println!("Part 1: {}", run_program(&mut registers, &program));

    let clone = program.clone();
    let handle1 = thread::spawn(|| {
        part2_bruteforce( 35184400000000, 1, clone );
    });

    let clone = program.clone();
    let handle2 = thread::spawn(|| {
        part2_bruteforce( 35184400000000, 2, clone );
    });

    let clone = program.clone();
    let handle3 = thread::spawn(|| {
        part2_bruteforce(35184400000000, 3, clone );
    });

    let clone = program.clone();
    let handle4 = thread::spawn(|| {
        part2_bruteforce(35184400000000, 4, clone );
    });

    handle1.join().unwrap();
    handle2.join().unwrap();
    handle3.join().unwrap();
    handle4.join().unwrap();

}
