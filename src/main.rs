use clap::Parser;
use std::{fs, io::{self, Read, Write}, path::PathBuf, process::ExitCode};
use syntect::{easy::HighlightLines, highlighting::ThemeSet, parsing::SyntaxSet, util::{as_24_bit_terminal_escaped, LinesWithEndings}};

#[derive(Parser)]
#[command(name="ccat", version, about="Print files with syntax highlighting")]
struct Args {
    /// Files to display; use - for standard input
    files: Vec<String>,
    /// Show line numbers
    #[arg(short='n', long)]
    line_numbers: bool,
    /// Theme name from the bundled Syntect themes
    #[arg(long, default_value="base16-ocean.dark")]
    theme: String,
    /// Disable ANSI colors
    #[arg(long)]
    no_color: bool,
    /// Print source without highlighting
    #[arg(long)]
    raw: bool,
    /// Force a syntax by name (e.g. Rust, JSON, Python)
    #[arg(long)]
    language: Option<String>,
}
fn read_input(name:&str)->io::Result<String>{
    if name=="-" { let mut s=String::new(); io::stdin().read_to_string(&mut s)?; Ok(s) }
    else { fs::read_to_string(name) }
}
fn render(name:&str, text:&str, args:&Args, ss:&SyntaxSet, themes:&ThemeSet)->Result<(),String>{
    if args.raw {
        print!("{text}");
        return Ok(());
    }
    if args.no_color {
        for (i,line) in text.lines().enumerate() {
            if args.line_numbers { println!("{:>4} │ {}",i+1,line); } else { println!("{line}"); }
        }
        return Ok(());
    }
    let syntax=if let Some(lang)=&args.language {
        ss.find_syntax_by_name(lang).or_else(||ss.find_syntax_by_extension(lang)).ok_or_else(||format!("unknown language: {lang}"))?
    } else {
        ss.find_syntax_for_file(name).ok().flatten().unwrap_or_else(||ss.find_syntax_plain_text())
    };
    let theme=themes.themes.get(&args.theme).ok_or_else(||format!("unknown theme '{}'; available: {}",args.theme,themes.themes.keys().cloned().collect::<Vec<_>>().join(", ")))?;
    let mut highlighter=HighlightLines::new(syntax,theme);
    let mut out=io::BufWriter::new(io::stdout().lock());
    for (i,line) in LinesWithEndings::from(text).enumerate() {
        let escaped=as_24_bit_terminal_escaped(&highlighter.highlight_line(line,ss).map_err(|e|e.to_string())?,false);
        if args.line_numbers { write!(out,"\x1b[2m{:>4} │\x1b[0m ",i+1).map_err(|e|e.to_string())?; }
        writeln!(out,"{}",escaped.trim_end_matches('\n')).map_err(|e|e.to_string())?;
    }
    out.flush().map_err(|e|e.to_string())
}
fn main()->ExitCode{
    let args=Args::parse();
    let names=if args.files.is_empty(){vec!["-".to_string()]}else{args.files.clone()};
    let ss=SyntaxSet::load_defaults_newlines(); let themes=ThemeSet::load_defaults();
    let mut failed=false;
    for (i,name) in names.iter().enumerate(){
        if names.len()>1 { if i>0 {println!();} println!("\x1b[2m── {name} ──\x1b[0m"); }
        match read_input(name).and_then(|s|render(name,&s,&args,&ss,&themes).map_err(|e|io::Error::new(io::ErrorKind::Other,e))) {
            Ok(())=>{}, Err(e)=>{eprintln!("ccat: {name}: {e}");failed=true;}
        }
    }
    if failed {ExitCode::FAILURE}else{ExitCode::SUCCESS}
}
