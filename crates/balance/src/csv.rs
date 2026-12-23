//! A table of the tool: written as CSV, or as Markdown in the report.

use std::path::Path;

/// Tells spreadsheets the file is UTF-8.
const BOM: &str = "\u{feff}";

/// Laid out for a French spreadsheet: `;` between cells, decimal comma.
#[derive(Debug, Clone, Default)]
pub struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    pub fn new(header: &[&str]) -> Self {
        Self {
            header: header.iter().map(|&cell| cell.to_owned()).collect(),
            rows: Vec::new(),
        }
    }

    pub fn row(&mut self, cells: impl IntoIterator<Item = String>) {
        self.rows.push(cells.into_iter().collect());
    }

    pub fn csv(&self) -> String {
        let mut text = String::from(BOM);
        for row in std::iter::once(&self.header).chain(&self.rows) {
            let cells: Vec<String> = row.iter().map(|cell| quoted(cell)).collect();
            text.push_str(&cells.join(";"));
            text.push('\n');
        }
        text
    }

    pub fn markdown(&self) -> String {
        let line = |cells: Vec<String>| format!("| {} |\n", cells.join(" | "));
        let mut text = line(self.header.clone());
        text.push_str(&line(vec!["---".to_owned(); self.header.len()]));
        for row in &self.rows {
            text.push_str(&line(row.clone()));
        }
        text
    }

    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.csv())
    }
}

fn quoted(cell: &str) -> String {
    if cell.contains([';', '"', '\n']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_owned()
    }
}

/// At most two decimals after a comma, none when they say nothing.
pub fn number(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_quoted_when_they_must_be() {
        let mut table = Table::new(&["a", "b"]);
        table.row(["1; 2".to_owned(), "say \"hi\"".to_owned()]);
        assert_eq!(table.csv(), "\u{feff}a;b\n\"1; 2\";\"say \"\"hi\"\"\"\n");
        assert_eq!(table.markdown().lines().count(), 3);
    }

    #[test]
    fn numbers_are_short() {
        assert_eq!(number(2.0), "2");
        assert_eq!(number(0.126), "0,13");
        assert_eq!(number(-0.001), "0");
        assert_eq!(number(100.5), "100,5");
    }
}
