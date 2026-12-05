//! Spreadsheets without LibreOffice: calamine reads XLSX, XLS and ODS, the csv library reads
//! CSV and TSV, and rust_xlsxwriter writes XLSX. Values come across; formatting doesn't.

use std::path::Path;

use calamine::{Data, Reader};

use crate::formats::ext_of;
use crate::jobs::{Fail, Res};

pub enum Cell {
    Empty,
    Text(String),
    Number(f64),
    Bool(bool),
}

pub struct Sheet {
    pub name: String,
    pub rows: Vec<Vec<Cell>>,
}

fn bad(e: impl std::fmt::Display) -> Fail {
    Fail::Failed(format!("Couldn't read this spreadsheet: {e}"))
}

pub fn read(path: &Path) -> Res<Vec<Sheet>> {
    let ext = ext_of(path);
    if ext == "csv" || ext == "tsv" {
        let bytes = std::fs::read(path)?;
        let text = String::from_utf8_lossy(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes)).into_owned();
        // Tabs for .tsv; for .csv, whichever of , ; or tab the first line uses most.
        let first = text.lines().next().unwrap_or("");
        let delim = if ext == "tsv" { b'\t' } else { [b',', b';', b'\t'].into_iter().max_by_key(|d| first.bytes().filter(|b| b == d).count()).unwrap_or(b',') };
        let mut r = csv::ReaderBuilder::new().has_headers(false).flexible(true).delimiter(delim).from_reader(text.as_bytes());
        let mut rows = Vec::new();
        for rec in r.records() {
            let rec = rec.map_err(bad)?;
            rows.push(rec.iter().map(|v| if v.is_empty() { Cell::Empty } else if let Ok(n) = v.trim().parse::<f64>() { if v.trim().starts_with('0') && v.trim().len() > 1 && !v.contains('.') { Cell::Text(v.into()) } else { Cell::Number(n) } } else { Cell::Text(v.into()) }).collect());
        }
        let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Sheet1".into());
        return Ok(vec![Sheet { name: name.chars().take(31).collect(), rows }]);
    }
    let mut book = calamine::open_workbook_auto(path).map_err(bad)?;
    let mut out = Vec::new();
    for name in book.sheet_names() {
        let range = book.worksheet_range(&name).map_err(bad)?;
        let rows = range
            .rows()
            .map(|r| {
                r.iter()
                    .map(|c| match c {
                        Data::Empty => Cell::Empty,
                        Data::Int(i) => Cell::Number(*i as f64),
                        Data::Float(f) => Cell::Number(*f),
                        Data::Bool(b) => Cell::Bool(*b),
                        Data::String(s) => Cell::Text(s.clone()),
                        other => Cell::Text(other.to_string()),
                    })
                    .collect()
            })
            .collect();
        out.push(Sheet { name, rows });
    }
    if out.is_empty() {
        return Err(bad("it has no sheets"));
    }
    Ok(out)
}

fn text(c: &Cell) -> String {
    match c {
        Cell::Empty => String::new(),
        Cell::Text(s) => s.clone(),
        Cell::Number(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Cell::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(),
    }
}

pub fn write_csv(book: &[Sheet], dest: &Path) -> Res {
    let mut w = csv::WriterBuilder::new().flexible(true).from_path(dest).map_err(|e| Fail::Failed(e.to_string()))?;
    for row in &book[0].rows {
        w.write_record(row.iter().map(text)).map_err(|e| Fail::Failed(e.to_string()))?;
    }
    w.flush()?;
    Ok(())
}

pub fn write_xlsx(book: &[Sheet], dest: &Path) -> Res {
    let err = |e: rust_xlsxwriter::XlsxError| Fail::Failed(format!("Couldn't write the spreadsheet: {e}"));
    let mut wb = rust_xlsxwriter::Workbook::new();
    for sheet in book {
        let ws = wb.add_worksheet();
        ws.set_name(sheet.name.chars().filter(|c| !"[]:*?/\\".contains(*c)).take(31).collect::<String>()).map_err(err)?;
        for (r, row) in sheet.rows.iter().enumerate().take(1_048_576) {
            for (c, cell) in row.iter().enumerate().take(16_384) {
                let (r, c) = (r as u32, c as u16);
                match cell {
                    Cell::Empty => {}
                    Cell::Text(s) => {
                        ws.write_string(r, c, s).map_err(err)?;
                    }
                    Cell::Number(n) => {
                        ws.write_number(r, c, *n).map_err(err)?;
                    }
                    Cell::Bool(b) => {
                        ws.write_boolean(r, c, *b).map_err(err)?;
                    }
                }
            }
        }
    }
    wb.save(dest).map_err(err)
}

pub fn write_html(book: &[Sheet], title: &str, dest: &Path) -> Res {
    use super::office::escape;
    let mut body = String::new();
    for sheet in book {
        if book.len() > 1 {
            body.push_str(&format!("<h2>{}</h2>\n", escape(&sheet.name)));
        }
        body.push_str("<table>\n");
        for row in &sheet.rows {
            body.push_str("<tr>");
            for c in row {
                let align = if matches!(c, Cell::Number(_)) { " style=\"text-align:right\"" } else { "" };
                body.push_str(&format!("<td{align}>{}</td>", escape(&text(c))));
            }
            body.push_str("</tr>\n");
        }
        body.push_str("</table>\n");
    }
    let html = format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>body{{font-family:sans-serif;margin:2em}}table{{border-collapse:collapse;margin-bottom:2em}}td{{border:1px solid #ccc;padding:.2em .5em}}</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        escape(title)
    );
    std::fs::write(dest, html)?;
    Ok(())
}
