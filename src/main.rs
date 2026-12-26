use clap::Parser;

#[derive(Parser)]
#[command(
    version,
    about = "Returns the Inverse Tangent in Radians to Six Decimal Places",
    after_help = "Example  atan 0"
)]
struct Cli {
    #[arg(
        required = true,
        num_args = 1,
        allow_negative_numbers = true,
        value_names = ["X"],
        action = clap::ArgAction::Set
    )]
    values: Vec<String>,
}

fn num(x: &str) -> Result<f64, String> {
    let value = x
        .parse::<f64>()
        .map_err(|_| format!("Invalid f64 value {x:?}"))?;
    if !value.is_finite() {
        return Err("Expected finite number".into());
    }
    Ok(value)
}

fn evaluate(a: &[String]) -> Result<String, String> {
    if a.len() != 1 {
        return Err("Expected X".into());
    }
    let s = a[0].as_str();
    let r = num(s)?.atan();
    if !r.is_finite() {
        return Err("Outside finite real domain".into());
    }
    let result = format!("{r:.6}");
    Ok(result.to_string())
}

fn main() {
    let cli = Cli::parse();
    match evaluate(&cli.values) {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(evaluate(&["0".to_owned()]).unwrap(), "0.000000");
    }

    #[test]
    fn second_case() {
        assert_eq!(evaluate(&["1".to_owned()]).unwrap(), "0.785398");
    }

    #[test]
    fn missing_input() {
        assert!(evaluate(&[]).is_err());
    }
}
