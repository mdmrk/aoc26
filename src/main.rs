mod days;

use days::get_days;

#[derive(Default)]
struct Args {
    day: usize,
    input: Option<String>,
    show_problem: bool,
}

impl Args {
    fn parse() -> Result<Args, String> {
        let mut args = Args::default();
        let mut env_args = std::env::args().skip(1);

        while let Some(arg) = env_args.next() {
            if arg == "-i" {
                if args.input.is_some() {
                    return Err("You can only provide one input")?;
                }
                args.input = Some(env_args.next().ok_or("Must provide a filepath")?);
            } else if arg == "-p" {
                args.show_problem = true;
            } else {
                args.day = arg
                    .parse()
                    .map_err(|_| "Must provide a valid positive number")?;
                if args.day < 1 || args.day > get_days().len() {
                    return Err("Day must be between 1 and 1".into());
                }
            }
        }

        if args.day == 0 {
            return Err("Must provide a day".into());
        }

        Ok(args)
    }
}

fn main() -> Result<(), String> {
    let args = Args::parse()?;

    let days = get_days();
    let index = args.day - 1;
    let day = &days[index];

    if args.show_problem {
        println!("{}", day.problem());
        return Ok(());
    }

    let input = match args.input {
        Some(filepath) => std::fs::read_to_string(&filepath)
            .map_err(|e| format!("Failed to use {}: {}", filepath, e.to_string()))?,
        None => day.input().into(),
    };

    println!("{}", day.part1(&input));
    println!("{}", day.part2(&input));

    Ok(())
}
