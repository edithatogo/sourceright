//! Quantitative table-cell and claim provenance sidecar (`111-quantitative-table-claim-provenance`).
//!
//! Consumes `citeweft::tabular` for neutral Markdown/HTML/PDF-layout grounding
//! and adds deterministic CSV coordinate parsing plus footnote-caution
//! propagation checks without mutating canonical CSL or legal citation models.

use std::io::{Cursor, Read};

use citeweft::tabular::{
    FootnoteMarkerKind, FootnoteMarkerLink, MAX_TABULAR_INPUT_BYTES, NumericIntervalToken,
    SuppressionKind, TableCellSpan, TabularError, TabularGroundingResult, ground_html_tables,
    ground_layout_tables, ground_markdown_tables,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::layout::LayoutDocument;

pub const QUANTITATIVE_SIDECAR_SCHEMA_VERSION: &str = "sourceright.quantitative_cell_provenance.v1";
const HIGH_RSE_THRESHOLD_PCT: f64 = 25.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableCellCoordinate {
    pub document_or_sheet_id: String,
    pub table_index: usize,
    pub row_index: usize,
    pub col_index: usize,
    pub header_path: Vec<String>,
    pub raw_cell_text: String,
    pub byte_start: usize,
    pub byte_end: usize,
    pub page_number: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuantitativeClaimInput {
    pub claim_id: String,
    pub document_or_sheet_id: String,
    pub expected_source_sha256: String,
    pub table_index: usize,
    pub row_index: usize,
    pub col_index: usize,
    pub cited_point_value: Option<f64>,
    pub cited_lower: Option<f64>,
    pub cited_upper: Option<f64>,
    pub rounding_tolerance: f64,
    pub carried_footnote_symbols: Vec<String>,
    pub carries_caution_flag: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuantitativeMatchStatus {
    VerifiedExact,
    VerifiedRounded,
    FootnoteCautionUnpropagated,
    Mismatch,
    SourceHashMismatch,
    NotRun,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FootnotePropagationCheck {
    pub source_symbols: Vec<String>,
    pub caution_or_suppression_symbols: Vec<String>,
    pub unpropagated_symbols: Vec<String>,
    pub high_rse_detected: bool,
    pub suppression_detected: bool,
    pub series_break_detected: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuantitativeClaimSidecar {
    pub schema_version: String,
    pub claim_id: String,
    pub source_sha256: String,
    pub coordinate: Option<TableCellCoordinate>,
    pub source_point_value: Option<f64>,
    pub source_lower: Option<f64>,
    pub source_upper: Option<f64>,
    pub source_rse_pct: Option<f64>,
    pub source_unit: Option<String>,
    pub suppression: Option<SuppressionKind>,
    pub footnote_check: FootnotePropagationCheck,
    pub status: QuantitativeMatchStatus,
    pub causal_validity_claimed: bool,
    pub diagnostics: Vec<String>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn cell_coord(doc_id: &str, cell: &TableCellSpan) -> TableCellCoordinate {
    TableCellCoordinate {
        document_or_sheet_id: doc_id.to_owned(),
        table_index: cell.table_index,
        row_index: cell.row_index,
        col_index: cell.col_index,
        header_path: cell.header_path.clone(),
        raw_cell_text: cell.raw_text.clone(),
        byte_start: cell.byte_start,
        byte_end: cell.byte_end,
        page_number: cell.page_number,
    }
}

fn check_footnotes(
    claim: &QuantitativeClaimInput,
    tok: Option<&NumericIntervalToken>,
    footnotes: &[&FootnoteMarkerLink],
) -> FootnotePropagationCheck {
    let source_symbols: Vec<String> = footnotes.iter().map(|f| f.symbol.clone()).collect();
    let high_rse_from_tok = tok
        .and_then(|t| t.rse_pct)
        .is_some_and(|rse| rse > HIGH_RSE_THRESHOLD_PCT);
    let suppression_from_tok = tok.is_some_and(|t| t.censoring_or_suppression.is_some());

    let mut caution_or_suppression_symbols = Vec::new();
    let mut high_rse_detected = high_rse_from_tok;
    let mut suppression_detected = suppression_from_tok;
    let mut series_break_detected = false;

    for f in footnotes {
        match f.kind {
            FootnoteMarkerKind::HighRse => {
                high_rse_detected = true;
                caution_or_suppression_symbols.push(f.symbol.clone());
            }
            FootnoteMarkerKind::Suppression => {
                suppression_detected = true;
                caution_or_suppression_symbols.push(f.symbol.clone());
            }
            FootnoteMarkerKind::SeriesBreak => {
                series_break_detected = true;
                caution_or_suppression_symbols.push(f.symbol.clone());
            }
            FootnoteMarkerKind::Caution => {
                caution_or_suppression_symbols.push(f.symbol.clone());
            }
            FootnoteMarkerKind::General => {}
        }
    }

    let unpropagated_symbols: Vec<String> = if claim.carries_caution_flag {
        Vec::new()
    } else {
        caution_or_suppression_symbols
            .iter()
            .filter(|sym| !claim.carried_footnote_symbols.contains(*sym))
            .cloned()
            .collect()
    };

    FootnotePropagationCheck {
        source_symbols,
        caution_or_suppression_symbols,
        unpropagated_symbols,
        high_rse_detected,
        suppression_detected,
        series_break_detected,
    }
}

/// Verify a quantitative claim against already-grounded `citeweft::tabular` output.
pub fn verify_quantitative_claim(
    claim: &QuantitativeClaimInput,
    grounded: &TabularGroundingResult,
) -> QuantitativeClaimSidecar {
    if grounded.source_sha256 != claim.expected_source_sha256 {
        return QuantitativeClaimSidecar {
            schema_version: QUANTITATIVE_SIDECAR_SCHEMA_VERSION.to_owned(),
            claim_id: claim.claim_id.clone(),
            source_sha256: grounded.source_sha256.clone(),
            coordinate: None,
            source_point_value: None,
            source_lower: None,
            source_upper: None,
            source_rse_pct: None,
            source_unit: None,
            suppression: None,
            footnote_check: FootnotePropagationCheck {
                source_symbols: Vec::new(),
                caution_or_suppression_symbols: Vec::new(),
                unpropagated_symbols: Vec::new(),
                high_rse_detected: false,
                suppression_detected: false,
                series_break_detected: false,
            },
            status: QuantitativeMatchStatus::SourceHashMismatch,
            causal_validity_claimed: false,
            diagnostics: vec![
                "source SHA-256 does not match expected archived artifact".to_owned(),
            ],
        };
    }

    let Some(cell) = grounded.cells.iter().find(|c| {
        c.table_index == claim.table_index
            && c.row_index == claim.row_index
            && c.col_index == claim.col_index
    }) else {
        return QuantitativeClaimSidecar {
            schema_version: QUANTITATIVE_SIDECAR_SCHEMA_VERSION.to_owned(),
            claim_id: claim.claim_id.clone(),
            source_sha256: grounded.source_sha256.clone(),
            coordinate: None,
            source_point_value: None,
            source_lower: None,
            source_upper: None,
            source_rse_pct: None,
            source_unit: None,
            suppression: None,
            footnote_check: FootnotePropagationCheck {
                source_symbols: Vec::new(),
                caution_or_suppression_symbols: Vec::new(),
                unpropagated_symbols: Vec::new(),
                high_rse_detected: false,
                suppression_detected: false,
                series_break_detected: false,
            },
            status: QuantitativeMatchStatus::Mismatch,
            causal_validity_claimed: false,
            diagnostics: vec![
                "declared table coordinate does not exist in grounded source".to_owned(),
            ],
        };
    };

    let tok = grounded.numeric_tokens.iter().find(|t| {
        t.table_index == claim.table_index
            && t.row_index == claim.row_index
            && t.col_index == claim.col_index
    });
    let cell_footnotes: Vec<&FootnoteMarkerLink> = grounded
        .footnotes
        .iter()
        .filter(|f| {
            f.table_index == claim.table_index
                && f.row_index == claim.row_index
                && f.col_index == claim.col_index
        })
        .collect();
    let fn_check = check_footnotes(claim, tok, &cell_footnotes);

    let (src_point, src_lo, src_hi, src_rse, src_unit, suppression) = match tok {
        Some(t) => (
            t.point_value,
            t.lower,
            t.upper,
            t.rse_pct,
            t.unit_or_denominator.clone(),
            t.censoring_or_suppression,
        ),
        None => (None, None, None, None, None, None),
    };

    let mut exact = true;
    let mut rounded = true;
    let tol = if claim.rounding_tolerance.is_finite() && claim.rounding_tolerance >= 0.0 {
        claim.rounding_tolerance
    } else {
        0.0
    };

    for (cited, actual) in [
        (claim.cited_point_value, src_point),
        (claim.cited_lower, src_lo),
        (claim.cited_upper, src_hi),
    ] {
        match (cited, actual) {
            (Some(c), Some(a)) => {
                let diff = (c - a).abs();
                if diff > 1e-9 {
                    exact = false;
                }
                if diff > tol + 1e-9 {
                    rounded = false;
                }
            }
            (None, None) => {}
            (Some(_), None) => {
                exact = false;
                rounded = false;
            }
            (None, Some(_)) => {}
        }
    }

    let mut diagnostics = Vec::new();
    let status = if !rounded {
        diagnostics.push("cited numeric value or interval exceeds rounding tolerance".to_owned());
        QuantitativeMatchStatus::Mismatch
    } else if !fn_check.unpropagated_symbols.is_empty()
        || (fn_check.high_rse_detected && !claim.carries_caution_flag)
        || (fn_check.suppression_detected && !claim.carries_caution_flag)
        || (fn_check.series_break_detected && !claim.carries_caution_flag)
    {
        diagnostics.push(
            "source cell carries caution, high-RSE, suppression, or series-break marker not propagated by claim"
                .to_owned(),
        );
        QuantitativeMatchStatus::FootnoteCautionUnpropagated
    } else if exact {
        QuantitativeMatchStatus::VerifiedExact
    } else {
        QuantitativeMatchStatus::VerifiedRounded
    };

    QuantitativeClaimSidecar {
        schema_version: QUANTITATIVE_SIDECAR_SCHEMA_VERSION.to_owned(),
        claim_id: claim.claim_id.clone(),
        source_sha256: grounded.source_sha256.clone(),
        coordinate: Some(cell_coord(&claim.document_or_sheet_id, cell)),
        source_point_value: src_point,
        source_lower: src_lo,
        source_upper: src_hi,
        source_rse_pct: src_rse,
        source_unit: src_unit,
        suppression,
        footnote_check: fn_check,
        status,
        causal_validity_claimed: false,
        diagnostics,
    }
}

/// Convenience helper verifying a quantitative claim against Markdown table text.
pub fn verify_markdown_quantitative_claim(
    claim: &QuantitativeClaimInput,
    raw_markdown: &str,
) -> Result<QuantitativeClaimSidecar, TabularError> {
    let grounded = ground_markdown_tables(raw_markdown)?;
    Ok(verify_quantitative_claim(claim, &grounded))
}

/// Convenience helper verifying a quantitative claim against HTML table text.
pub fn verify_html_quantitative_claim(
    claim: &QuantitativeClaimInput,
    raw_html: &str,
) -> Result<QuantitativeClaimSidecar, TabularError> {
    let grounded = ground_html_tables(raw_html)?;
    Ok(verify_quantitative_claim(claim, &grounded))
}

/// Convenience helper verifying a quantitative claim against PDF layout token IR.
pub fn verify_layout_quantitative_claim(
    claim: &QuantitativeClaimInput,
    doc: &LayoutDocument,
) -> Result<QuantitativeClaimSidecar, TabularError> {
    let grounded = ground_layout_tables(doc)?;
    Ok(verify_quantitative_claim(claim, &grounded))
}

/// Convenience helper verifying a quantitative claim against simple CSV tables.
pub fn verify_csv_quantitative_claim(
    claim: &QuantitativeClaimInput,
    raw_csv: &str,
) -> Result<QuantitativeClaimSidecar, TabularError> {
    let mut md = String::new();
    let mut lines = raw_csv.lines();
    let Some(header) = lines.next() else {
        return Err(TabularError::EmptyInput);
    };
    let cols: Vec<&str> = header.split(',').map(str::trim).collect();
    md.push('|');
    for c in &cols {
        md.push(' ');
        md.push_str(c);
        md.push_str(" |");
    }
    md.push('\n');
    md.push('|');
    for _ in &cols {
        md.push_str(" --- |");
    }
    md.push('\n');
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        md.push('|');
        for cell in line.split(',').map(str::trim) {
            md.push(' ');
            md.push_str(cell);
            md.push_str(" |");
        }
        md.push('\n');
    }
    let mut grounded = ground_markdown_tables(&md)?;
    grounded.source_sha256 = sha256_hex(raw_csv.as_bytes());
    Ok(verify_quantitative_claim(claim, &grounded))
}

fn read_zip_entry_bounded(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    name: &str,
) -> Result<String, TabularError> {
    let entry = archive
        .by_name(name)
        .map_err(|_| TabularError::InvalidLayout)?;
    let limit = MAX_TABULAR_INPUT_BYTES as u64;
    let mut buf = Vec::new();
    entry
        .take(limit + 1)
        .read_to_end(&mut buf)
        .map_err(|_| TabularError::InvalidLayout)?;
    if buf.len() > MAX_TABULAR_INPUT_BYTES {
        return Err(TabularError::OversizedInput {
            limit: MAX_TABULAR_INPUT_BYTES,
        });
    }
    String::from_utf8(buf).map_err(|_| TabularError::InvalidLayout)
}

fn parse_xlsx_col_index(cell_ref: &str) -> Option<usize> {
    let mut col = 0usize;
    let mut seen = false;
    for b in cell_ref.bytes() {
        if b.is_ascii_alphabetic() {
            seen = true;
            col = col
                .checked_mul(26)?
                .checked_add((b.to_ascii_uppercase() - b'A') as usize + 1)?;
        } else {
            break;
        }
    }
    seen.then(|| col - 1)
}

fn parse_xlsx_shared_strings(xml: &str) -> Result<Vec<String>, TabularError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| TabularError::InvalidLayout)?;
    let mut out = Vec::new();
    for si in doc.descendants().filter(|n| n.has_tag_name("si")) {
        let mut s = String::new();
        for t in si.descendants().filter(|n| n.has_tag_name("t")) {
            if let Some(text) = t.text() {
                s.push_str(text);
            }
        }
        out.push(s);
    }
    Ok(out)
}

fn is_footnote_row_text(text: &str) -> bool {
    let body = text.trim_start();
    ["*", "†", "‡", "§", "<LOQ", "np", "n.a."]
        .iter()
        .any(|sym| {
            body.strip_prefix(sym).is_some_and(|rest| {
                rest.starts_with(':')
                    || rest.starts_with(' ')
                    || rest.starts_with(')')
                    || rest.starts_with('.')
            })
        })
}

/// Convenience helper verifying a quantitative claim against the first worksheet of an XLSX archive.
pub fn verify_xlsx_quantitative_claim(
    claim: &QuantitativeClaimInput,
    raw_xlsx_bytes: &[u8],
) -> Result<QuantitativeClaimSidecar, TabularError> {
    if raw_xlsx_bytes.is_empty() {
        return Err(TabularError::EmptyInput);
    }
    if raw_xlsx_bytes.len() > MAX_TABULAR_INPUT_BYTES {
        return Err(TabularError::OversizedInput {
            limit: MAX_TABULAR_INPUT_BYTES,
        });
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(raw_xlsx_bytes))
        .map_err(|_| TabularError::InvalidLayout)?;

    let shared_strings = if archive.index_for_name("xl/sharedStrings.xml").is_some() {
        let xml = read_zip_entry_bounded(&mut archive, "xl/sharedStrings.xml")?;
        parse_xlsx_shared_strings(&xml)?
    } else {
        Vec::new()
    };

    let sheet_name = if archive.index_for_name("xl/worksheets/sheet1.xml").is_some() {
        "xl/worksheets/sheet1.xml".to_owned()
    } else {
        let mut candidates: Vec<String> = archive
            .file_names()
            .filter_map(Result::ok)
            .filter(|n| n.starts_with("xl/worksheets/sheet") && n.ends_with(".xml"))
            .map(std::borrow::Cow::into_owned)
            .collect();
        candidates.sort();
        candidates
            .into_iter()
            .next()
            .ok_or(TabularError::EmptyInput)?
    };
    let sheet_xml = read_zip_entry_bounded(&mut archive, &sheet_name)?;
    let doc = roxmltree::Document::parse(&sheet_xml).map_err(|_| TabularError::InvalidLayout)?;

    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut max_cols = 0usize;
    for row_node in doc.descendants().filter(|n| n.has_tag_name("row")) {
        let mut row: Vec<String> = Vec::new();
        for c_node in row_node.children().filter(|n| n.has_tag_name("c")) {
            let col_idx = c_node
                .attribute("r")
                .and_then(parse_xlsx_col_index)
                .unwrap_or(row.len());
            if col_idx >= row.len() {
                row.resize(col_idx + 1, String::new());
            }
            let cell_type = c_node.attribute("t").unwrap_or("");
            let value = match cell_type {
                "s" => c_node
                    .children()
                    .find(|n| n.has_tag_name("v"))
                    .and_then(|v| v.text())
                    .and_then(|s| s.trim().parse::<usize>().ok())
                    .and_then(|idx| shared_strings.get(idx))
                    .cloned()
                    .unwrap_or_default(),
                "inlineStr" => c_node
                    .descendants()
                    .filter(|n| n.has_tag_name("t"))
                    .filter_map(|t| t.text())
                    .collect::<String>(),
                _ => c_node
                    .children()
                    .find(|n| n.has_tag_name("v"))
                    .and_then(|v| v.text())
                    .unwrap_or("")
                    .to_owned(),
            };
            row[col_idx] = value.replace('|', "/").replace(['\r', '\n'], " ");
        }
        max_cols = max_cols.max(row.len());
        rows.push(row);
    }

    if rows.is_empty() || max_cols == 0 {
        return Err(TabularError::EmptyInput);
    }

    let mut table_rows: Vec<&[String]> = Vec::new();
    let mut footnote_lines: Vec<String> = Vec::new();
    for row in &rows {
        let non_empty: Vec<&str> = row
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if !table_rows.is_empty() && non_empty.len() == 1 && is_footnote_row_text(non_empty[0]) {
            footnote_lines.push(non_empty[0].to_owned());
        } else {
            table_rows.push(row);
        }
    }
    if table_rows.is_empty() {
        return Err(TabularError::EmptyInput);
    }

    let mut md = String::new();
    for (idx, row) in table_rows.iter().enumerate() {
        md.push('|');
        for col in 0..max_cols {
            let cell = row.get(col).map_or("", |s| s.trim());
            md.push(' ');
            md.push_str(cell);
            md.push_str(" |");
        }
        md.push('\n');
        if idx == 0 {
            md.push('|');
            for _ in 0..max_cols {
                md.push_str(" --- |");
            }
            md.push('\n');
        }
    }
    if !footnote_lines.is_empty() {
        md.push('\n');
        for line in footnote_lines {
            md.push_str(&line);
            md.push('\n');
        }
    }

    let mut grounded = ground_markdown_tables(&md)?;
    grounded.source_sha256 = sha256_hex(raw_xlsx_bytes);
    Ok(verify_quantitative_claim(claim, &grounded))
}
