//! Student ID numbers (German "Matrikelnummer").
//!
//! A bare run of six or seven digits is just as often a points total, an
//! order number or an extension, so a number only counts when the text says
//! what it is: a cue word right before it ("Matrikelnummer: 1234567"), a list
//! following such a cue ("Matrikelnummern 1234567, 2345678 und 3456789"), or
//! a table column whose header is a cue word. Tables matter most in practice:
//! grade lists copied out of a spreadsheet or an LMS export.
//!
//! Six digits cover older cohorts, seven digits newer ones; eight or more
//! digits are rejected so account and invoice numbers stay out.

use regex::Regex;
use std::sync::LazyLock;

use crate::types::{DetectionSource, EntityType, PiiSpan};

const BASE_SCORE: f64 = 0.90;

const CUE: &str = concat!(
    r"(?:matrikel(?:[\s\-]?(?:nummer|nummern|nr))?",
    r"|matr\.?\s?-?\s?nr|mat\.?\s?-?\s?nr|matnr",
    r"|student[\s\-]?(?:id|number|no)s?",
    r"|matriculation\s+(?:number|no)s?)\.?"
);

/// Cue, then up to 25 characters without digits or line breaks, then the
/// number. Excluding digits from the gap means the first number after the
/// cue is the one that has to fit; a phone extension cannot be skipped over.
static INLINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"(?i)\b{CUE}[^\d\n]{{0,25}}?(\d{{6,7}})\b")).unwrap()
});

static LIST_CONTINUATION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*(?:,|;|/|&|\band\b|\bund\b|\boder\b|\bor\b)\s*(\d{6,7})\b").unwrap()
});

static HEADER_CELL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r#"(?i)^[\s*#_"]*{CUE}[\s*_:"]*$"#)).unwrap());

static NUMBER_CELL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*"?(\d{6,7})"?\s*$"#).unwrap());

static MARKDOWN_RULE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\|?\s*:?-{3,}").unwrap());

const DELIMITERS: &[char] = &['\t', ';', '|', ','];

fn span(text: &str, start: usize, end: usize) -> PiiSpan {
    PiiSpan::new(
        start,
        end,
        EntityType::StudentId,
        BASE_SCORE,
        text[start..end].to_string(),
        DetectionSource::Regex,
    )
}

fn detect_inline(text: &str, spans: &mut Vec<PiiSpan>) {
    for caps in INLINE_RE.captures_iter(text) {
        let number = caps.get(1).unwrap();
        spans.push(span(text, number.start(), number.end()));

        let mut cursor = number.end();
        while let Some(next) = LIST_CONTINUATION_RE.captures(&text[cursor..]) {
            let m = next.get(1).unwrap();
            spans.push(span(text, cursor + m.start(), cursor + m.end()));
            cursor += m.end();
        }
    }
}

/// A line with its byte offset into the full text, without the line break.
fn lines_with_offsets(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut offset = 0;
    for raw in text.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\n', '\r']);
        out.push((offset, line));
        offset += raw.len();
    }
    out
}

/// Cells of a line with their byte offsets relative to the line start.
fn cells(line: &str, delimiter: Option<char>) -> Vec<(usize, &str)> {
    let Some(delimiter) = delimiter else {
        return vec![(0, line)];
    };
    let mut out = Vec::new();
    let mut start = 0;
    for (i, c) in line.char_indices() {
        if c == delimiter {
            out.push((start, &line[start..i]));
            start = i + c.len_utf8();
        }
    }
    out.push((start, &line[start..]));
    out
}

/// Finds the header column that names student IDs. A line consisting of the
/// cue alone is treated as a one-column table, the shape of a pasted list.
fn header_column(line: &str) -> Option<(Option<char>, usize)> {
    for &delimiter in DELIMITERS {
        if !line.contains(delimiter) {
            continue;
        }
        if let Some(index) = cells(line, Some(delimiter))
            .iter()
            .position(|(_, cell)| HEADER_CELL_RE.is_match(cell))
        {
            return Some((Some(delimiter), index));
        }
    }
    HEADER_CELL_RE.is_match(line).then_some((None, 0))
}

fn detect_tables(text: &str, spans: &mut Vec<PiiSpan>) {
    let lines = lines_with_offsets(text);
    let mut i = 0;
    while i < lines.len() {
        let Some((delimiter, column)) = header_column(lines[i].1) else {
            i += 1;
            continue;
        };
        i += 1;
        while i < lines.len() {
            let (line_offset, line) = lines[i];
            if line.trim().is_empty() {
                break;
            }
            if MARKDOWN_RULE_RE.is_match(line) {
                i += 1;
                continue;
            }
            if let Some(d) = delimiter {
                if !line.contains(d) {
                    break;
                }
            }
            let row = cells(line, delimiter);
            if let Some((cell_offset, cell)) = row.get(column) {
                if let Some(m) = NUMBER_CELL_RE.captures(cell).and_then(|c| c.get(1)) {
                    let start = line_offset + cell_offset + m.start();
                    spans.push(span(text, start, start + m.len()));
                }
            } else if delimiter.is_none() {
                break;
            }
            i += 1;
        }
    }
}

/// Returns student ID spans. Overlaps between the inline and the table pass
/// are possible and left to the span merger.
pub fn detect_student_ids(text: &str) -> Vec<PiiSpan> {
    let mut spans = Vec::new();
    detect_inline(text, &mut spans);
    detect_tables(text, &mut spans);
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<String> {
        let mut out: Vec<String> = detect_student_ids(text).into_iter().map(|s| s.text).collect();
        out.sort();
        out.dedup();
        out
    }

    #[test]
    fn cue_spellings_before_a_number() {
        for text in [
            "Matrikelnummer: 1012345",
            "Matrikelnummer:1012345",
            "meine matrikelnummer 1012345",
            "Matrikel-Nr. 1012345",
            "Matrikelnr: 1012345",
            "Matr.-Nr.: 1012345",
            "MATR.-NR. 1012345",
            "Matr.Nr 1012345",
            "Mat.Nr. 1012345",
            "MatNr 1012345",
            "Student ID: 1012345",
            "matriculation number 1012345",
            "Name: Erika Beispiel (Matrikelnummer 1012345)",
        ] {
            assert_eq!(found(text), vec!["1012345"], "{text}");
        }
    }

    #[test]
    fn six_digit_numbers_of_older_cohorts() {
        assert_eq!(found("Matrikelnummer: 812345"), vec!["812345"]);
    }

    #[test]
    fn span_covers_only_the_digits() {
        let text = "Matr.-Nr.: 1012345, Fachbereich 3";
        let spans = detect_student_ids(text);
        assert_eq!(spans.len(), 1);
        assert_eq!(&text[spans[0].start..spans[0].end], "1012345");
        assert_eq!(spans[0].entity_type, EntityType::StudentId);
    }

    #[test]
    fn numbers_without_cue_are_ignored() {
        for text in [
            "Die Klausur hatte 1012345 Teilnehmende",
            "Bestellnummer 1012345",
            "Bewerbernummer: 81234",
            "Kurs-ID 4490",
            "Telefon 0211 4351-1234",
            "Punkte: 812345",
        ] {
            assert!(found(text).is_empty(), "{text}");
        }
    }

    #[test]
    fn wrong_lengths_after_a_cue_are_ignored() {
        assert!(found("Matrikelnummer: 12345").is_empty());
        assert!(found("Matrikelnummer: 12345678").is_empty());
    }

    #[test]
    fn gap_does_not_skip_over_another_number() {
        assert!(found("Matrikelnummer bitte an Durchwahl 1234, Raum 1012345").is_empty());
    }

    #[test]
    fn cue_does_not_reach_across_lines() {
        assert!(found("Matrikelnummer\nPunkte gesamt 1012345 und mehr").is_empty());
    }

    #[test]
    fn list_after_a_cue() {
        assert_eq!(
            found("Matrikelnummern 1012345, 1023456 und 812345 fehlen noch"),
            vec!["1012345", "1023456", "812345"]
        );
    }

    #[test]
    fn semicolon_table_with_header() {
        let text = "Name;Matrikelnummer;Punkte\nErika Beispiel;1012345;45\nMax Muster;812345;38\n";
        assert_eq!(found(text), vec!["1012345", "812345"]);
    }

    #[test]
    fn points_column_is_not_taken() {
        let text = "Matrikelnummer\tPunkte\n1012345\t1023456\n";
        assert_eq!(found(text), vec!["1012345"]);
    }

    #[test]
    fn tab_table_from_a_spreadsheet() {
        let text = "Nr.\tMatr.-Nr.\tNote\n1\t1012345\t1,7\n2\t812345\t2,3";
        assert_eq!(found(text), vec!["1012345", "812345"]);
    }

    #[test]
    fn markdown_table() {
        let text = "| Name | Matrikelnummer | Punkte |\n|---|---|---|\n| Erika | 1012345 | 45 |\n| Max | 812345 | 38 |";
        assert_eq!(found(text), vec!["1012345", "812345"]);
    }

    #[test]
    fn quoted_csv_cells() {
        let text = "\"Name\",\"Matrikelnummer\"\n\"Erika\",\"1012345\"";
        assert_eq!(found(text), vec!["1012345"]);
    }

    #[test]
    fn one_column_list_under_a_header() {
        let text = "Matrikelnummer\n1012345\n812345\n\n999999 steht nach der Leerzeile";
        assert_eq!(found(text), vec!["1012345", "812345"]);
    }

    #[test]
    fn table_ends_at_a_blank_line() {
        let text = "Name;Matrikelnummer\nErika;1012345\n\nAndere;1023456";
        assert_eq!(found(text), vec!["1012345"]);
    }

    #[test]
    fn table_offsets_point_at_the_digits() {
        let text = "Name;Matrikelnummer\nJörg Müller;1012345";
        let spans = detect_student_ids(text);
        assert_eq!(spans.len(), 1);
        assert_eq!(&text[spans[0].start..spans[0].end], "1012345");
    }

    #[test]
    fn crlf_line_endings() {
        let text = "Name;Matrikelnummer\r\nErika;1012345\r\n";
        assert_eq!(found(text), vec!["1012345"]);
    }
}
