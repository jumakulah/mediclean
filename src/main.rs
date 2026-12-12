use clap::Parser;
use csv::{ReaderBuilder, Writer};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

#[derive(Parser)]
#[command(
    name = "mediclean",
    version = "0.1.0",
    about = "Healthcare Data Cleaning CLI"
)]
struct Args {
    /// Input CSV file
    input: String,

    /// Output CSV file
    #[arg(short, long, default_value = "cleaned.csv")]
    output: String,

    /// Data quality report
    #[arg(short, long, default_value = "report.txt")]
    report: String,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("MediClean Error: {}", error);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    println!("Welcome to MediClean CLI");

    if Path::new(&args.output).exists() {
        return Err("Output file already exists. Choose another filename.".into());
    }

    if Path::new(&args.report).exists() {
        return Err("Report file already exists. Choose another filename.".into());
    }

    let mut reader = ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_path(&args.input)?;

    let headers = reader.headers()?.clone();

    if headers.is_empty() {
        return Err("The input CSV file is empty.".into());
    }

    let mut unique_records = HashSet::new();
    let mut cleaned_records = Vec::new();
    let mut total_records = 0;
    let mut duplicates = 0;
    let mut missing_values = 0;

    for result in reader.records() {
        let record = result?;
        total_records += 1;

        for field in record.iter() {
            if field.is_empty() {
                missing_values += 1;
            }
        }

        let key: Vec<String> = record.iter().map(String::from).collect();

        if unique_records.insert(key) {
            cleaned_records.push(record);
        } else {
            duplicates += 1;
        }
    }

    let duplicate_rate = if total_records > 0 {
        duplicates as f64 / total_records as f64 * 100.0
    } else {
        0.0
    };

    let report = format!(
        "MEDICLEAN DATA QUALITY REPORT\n\
        =============================\n\
        Input file: {}\n\
        Total records: {}\n\
        Duplicates removed: {}\n\
        Missing values in input: {}\n\
        Cleaned records: {}\n\
        Duplicate rate: {:.2}%\n\
        Output file: {}\n\
        Status: Cleaning successful\n",
        args.input,
        total_records,
        duplicates,
        missing_values,
        cleaned_records.len(),
        duplicate_rate,
        args.output
    );

    let output_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args.output)?;

    let output_result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let mut writer = Writer::from_writer(output_file);
        writer.write_record(&headers)?;

        for record in &cleaned_records {
            writer.write_record(record)?;
        }

        writer.flush()?;
        Ok(())
    })();

    if let Err(error) = output_result {
        let _ = fs::remove_file(&args.output);
        return Err(error);
    }

    let mut report_file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args.report)
    {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_file(&args.output);
            return Err(error.into());
        }
    };

    if let Err(error) = report_file.write_all(report.as_bytes()) {
        drop(report_file);
        let _ = fs::remove_file(&args.output);
        let _ = fs::remove_file(&args.report);
        return Err(error.into());
    }

    println!("{}", report);
    println!("Report saved: {}", args.report);

    Ok(())
}
