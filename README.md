
# MediClean CLI

**Clean data. Better healthcare insights.**

MediClean is a lightweight command-line tool built in Rust
for cleaning and analysing healthcare CSV datasets.

## The Problem

Healthcare datasets often contain duplicate records,
missing values and inconsistent formatting.
Manual data cleaning can be time-consuming and error-prone.

## The Solution

MediClean automates essential data-cleaning tasks
and generates a data quality report.

## Features

- Automatic CSV processing
- Duplicate record removal
- Missing value detection
- Whitespace removal
- Cleaned dataset export
- Automatic data quality reports
- File overwrite protection
- CSV structure validation
- Custom command-line arguments
- Local data processing

## Target Audience

- Healthcare data analysts
- Health informatics students
- Medical researchers
- Data scientists
- Healthcare organisations

## Installation from Source

Requirements: Rust and Cargo.

    cargo build --release

## Usage

    ./target/release/mediclean patients.csv

Custom output filenames:

    ./target/release/mediclean patients.csv -o cleaned.csv -r report.txt

Help menu:

    ./target/release/mediclean --help

Use new output filenames if the files already exist.

## Example Results

| Metric | Result |
|---|---:|
| Original records | 6 |
| Duplicates removed | 1 |
| Missing values | 1 |
| Cleaned records | 5 |
| Duplicate rate | 16.67% |

## Privacy and Data Integrity

MediClean processes data locally without uploading it
to external servers. Original input files are preserved.
Missing patient information is not invented.

## Technologies

- Rust
- Cargo
- Clap
- CSV library
- Git and GitHub

## Project Status

Version 0.1.0 - Functional prototype.

This project uses fictional patient data for demonstration.
It has not been validated for clinical production use.

## Author

Juma Mwakurira Kulah

Health Informatics
Deggendorf Institute of Technology

Developed as part of the Digital Business Skills module.
