use std::process::ExitCode;

use durparse::{format_millis, parse_millis, to_unit, Unit};

const USAGE: &str = "usage: durparse <duration> [--to sec|ms|min|h|human]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.is_empty() {
        return Err(USAGE.to_string());
    }

    let mut source: Option<&str> = None;
    let mut target = Unit::Second;
    let mut human = false;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--help" || arg == "-h" {
            return Err(USAGE.to_string());
        }
        if arg == "--to" {
            let value = args.get(index + 1).ok_or_else(|| USAGE.to_string())?;
            apply_target(value, &mut target, &mut human)?;
            index += 2;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--to=") {
            apply_target(value, &mut target, &mut human)?;
            index += 1;
            continue;
        }
        if source.is_none() {
            source = Some(arg);
            index += 1;
            continue;
        }
        return Err(USAGE.to_string());
    }

    let text = source.ok_or_else(|| USAGE.to_string())?;
    let millis = parse_millis(text).map_err(|error| error.to_string())?;

    if human {
        return Ok(format_millis(millis));
    }
    if target == Unit::Millisecond {
        return Ok(millis.to_string());
    }
    Ok(trim_float(to_unit(millis, target)))
}

fn apply_target(value: &str, target: &mut Unit, human: &mut bool) -> Result<(), String> {
    match value {
        "sec" => *target = Unit::Second,
        "ms" => *target = Unit::Millisecond,
        "min" => *target = Unit::Minute,
        "h" => *target = Unit::Hour,
        "human" => *human = true,
        other => return Err(format!("unknown target '{other}'")),
    }
    Ok(())
}

fn trim_float(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as u64)
    } else {
        format!("{value:.3}")
    }
}
