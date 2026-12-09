use crate::budget::{Finding, FindingKind};
use crate::model::{Metric, Outcome, Report, METRICS};

/// Output formats for `sorometer run` and `sorometer compare`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Table,
    Markdown,
    Json,
}

impl Format {
    pub fn from_name(name: &str) -> Option<Format> {
        match name {
            "table" => Some(Format::Table),
            "markdown" | "md" => Some(Format::Markdown),
            "json" => Some(Format::Json),
            _ => None,
        }
    }
}

const COLUMNS: [Metric; 6] = [
    Metric::Instructions,
    Metric::MemBytes,
    Metric::LedgerEntries,
    Metric::WriteBytes,
    Metric::EventsBytes,
    Metric::Fee,
];

fn header(metric: Metric) -> &'static str {
    match metric {
        Metric::Instructions => "CPU instructions",
        Metric::MemBytes => "Memory",
        Metric::ReadEntries => "Disk reads",
        Metric::WriteEntries => "Writes",
        Metric::LedgerEntries => "Entries",
        Metric::ReadBytes => "Read bytes",
        Metric::WriteBytes => "Write bytes",
        Metric::EventsBytes => "Event bytes",
        Metric::Fee => "Fee (stroops)",
    }
}

/// Groups digits in thousands: 1234567 -> "1,234,567".
pub fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// A value with its share of the network limit, like "1,234 (3%)".
fn cell(report: &Report, metric: Metric, value: i64) -> String {
    match metric.limit(&report.limits) {
        Some(limit) if limit > 0 => {
            format!("{} ({}%)", thousands(value), value * 100 / limit)
        }
        _ => thousands(value),
    }
}

fn rows(report: &Report) -> Vec<Vec<String>> {
    report
        .measurements
        .iter()
        .map(|m| {
            let mut row = vec![m.name.clone()];
            match &m.outcome {
                Outcome::Ok => {
                    row.extend(COLUMNS.iter().map(|&c| cell(report, c, c.value(m))));
                }
                // The message goes under the table, so a long error does not
                // widen every column.
                Outcome::Error { .. } => {
                    row.extend(std::iter::repeat_n("-".to_string(), COLUMNS.len()));
                }
            }
            row
        })
        .collect()
}

fn errors(report: &Report) -> Vec<String> {
    report
        .measurements
        .iter()
        .filter_map(|m| match &m.outcome {
            Outcome::Error { message } => Some(format!("`{}` failed: {message}", m.name)),
            Outcome::Ok => None,
        })
        .collect()
}

fn headers() -> Vec<String> {
    let mut h = vec!["Call".to_string()];
    h.extend(COLUMNS.iter().map(|&c| header(c).to_string()));
    h
}

/// Lines of a plain-text table: the first column left-aligned, the rest
/// right-aligned, each as wide as its widest cell.
fn aligned(headers: &[String], rows: &[Vec<String>]) -> Vec<String> {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
    for row in rows {
        for (i, c) in row.iter().enumerate() {
            widths[i] = widths[i].max(c.len());
        }
    }
    let line = |cells: &[String]| {
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if i == 0 {
                    format!("{c:<w$}", w = widths[i])
                } else {
                    format!("{c:>w$}", w = widths[i])
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
            .trim_end()
            .to_string()
    };
    let mut out = vec![line(headers)];
    out.extend(rows.iter().map(|r| line(r)));
    out
}

/// Lines of a Markdown table.
fn markdown_table(headers: &[String], rows: &[Vec<String>]) -> Vec<String> {
    let mut out = vec![
        format!("| {} |", headers.join(" | ")),
        format!("|{}", "---|".repeat(headers.len())),
    ];
    for row in rows {
        let cells: Vec<String> = row.iter().map(|c| markdown_cell(c)).collect();
        out.push(format!("| {} |", cells.join(" | ")));
    }
    out
}

fn table(report: &Report) -> String {
    let mut out = aligned(&headers(), &rows(report));
    out.extend(errors(report));
    out.push(String::new());
    out.push(format!(
        "Percentages are of the per-transaction limit ({}).",
        report.limits.source
    ));
    out.join("\n")
}

/// Keeps a value inside one Markdown table cell.
fn markdown_cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn markdown(report: &Report) -> String {
    let mut out = markdown_table(&headers(), &rows(report));
    let failed = errors(report);
    if !failed.is_empty() {
        out.push(String::new());
        out.extend(failed);
    }
    out.push(String::new());
    out.push(format!(
        "Percentages are of the per-transaction limit ({}).",
        report.limits.source
    ));
    out.join("\n")
}

/// The findings from `budget::check` alone, one per line: what `--quiet`
/// prints. Empty when there are none.
pub fn render_findings(findings: &[Finding], format: Format) -> String {
    let bullet = if format == Format::Markdown { "- " } else { "" };
    findings
        .iter()
        .map(|f| {
            let mark = match f.kind {
                FindingKind::Warning => "warning",
                FindingKind::Failure => "FAIL",
            };
            format!("{bullet}{mark}: {}\n", f.message)
        })
        .collect()
}

/// Appends the findings from `budget::check` under a rendered table.
fn push_findings(out: &mut String, findings: &[Finding], format: Format) {
    if findings.is_empty() {
        return;
    }
    out.push_str("\n\n");
    out.push_str(&render_findings(findings, format));
}

/// Renders a report, followed by any findings from `budget::check`.
pub fn render(report: &Report, findings: &[Finding], format: Format) -> String {
    let mut out = match format {
        Format::Json => {
            return serde_json::to_string_pretty(report).expect("reports always serialize")
        }
        Format::Table => table(report),
        Format::Markdown => markdown(report),
    };
    push_findings(&mut out, findings, format);
    out
}

// === Diffs

/// A diff cell: the value alone when it did not change, otherwise
/// "before -> after (+x.y%)".
fn change(old: i64, new: i64) -> String {
    if old == new {
        return thousands(new);
    }
    let pct = if old == 0 {
        "new".to_string()
    } else {
        // Tenths of a percent, so a small change does not read as 0%.
        let permille = (i128::from(new) - i128::from(old)) * 1000 / i128::from(old);
        let sign = if new < old { "-" } else { "+" };
        let p = permille.unsigned_abs();
        format!("{sign}{}.{}%", p / 10, p % 10)
    };
    format!("{} -> {} ({pct})", thousands(old), thousands(new))
}

/// One row per call in `current`, then one per call that only `baseline`
/// has, and a summary of what changed.
fn diff_rows(baseline: &Report, current: &Report) -> (Vec<Vec<String>>, String) {
    let blank = || std::iter::repeat_n("-".to_string(), COLUMNS.len());
    let values = |m| COLUMNS.iter().map(move |&c| thousands(c.value(m)));
    let (mut changed, mut unchanged, mut added, mut removed) = (0, 0, 0, 0);
    let mut rows = Vec::new();
    for m in &current.measurements {
        let mut row = Vec::new();
        match (baseline.get(&m.name), &m.outcome) {
            // The error is listed under the table.
            (_, Outcome::Error { .. }) => {
                row.push(m.name.clone());
                row.extend(blank());
            }
            (Some(before), Outcome::Ok) if before.outcome == Outcome::Ok => {
                // Count every metric, not only the columns shown.
                if METRICS.iter().any(|x| x.value(before) != x.value(m)) {
                    changed += 1;
                } else {
                    unchanged += 1;
                }
                row.push(m.name.clone());
                row.extend(COLUMNS.iter().map(|&c| change(c.value(before), c.value(m))));
            }
            (Some(_), Outcome::Ok) => {
                row.push(format!("{} (failed in baseline)", m.name));
                row.extend(values(m));
            }
            (None, Outcome::Ok) => {
                added += 1;
                row.push(format!("{} (new)", m.name));
                row.extend(values(m));
            }
        }
        rows.push(row);
    }
    for before in &baseline.measurements {
        if current.get(&before.name).is_none() {
            removed += 1;
            let mut row = vec![format!("{} (removed)", before.name)];
            row.extend(blank());
            rows.push(row);
        }
    }
    let summary = format!(
        "Against the baseline: {changed} changed, {unchanged} unchanged, {added} new, {removed} removed. Changes are relative to the baseline value."
    );
    (rows, summary)
}

/// Renders `current` against `baseline`: each cell shows the baseline value,
/// the current value and the change, so improvements show as well as
/// regressions. Findings follow. JSON output is the current report, as with
/// [`render`].
pub fn render_diff(
    baseline: &Report,
    current: &Report,
    findings: &[Finding],
    format: Format,
) -> String {
    let (rows, summary) = diff_rows(baseline, current);
    let mut lines = match format {
        Format::Json => return render(current, findings, format),
        Format::Table => aligned(&headers(), &rows),
        Format::Markdown => markdown_table(&headers(), &rows),
    };
    let failed = errors(current);
    if !failed.is_empty() && format == Format::Markdown {
        lines.push(String::new());
    }
    lines.extend(failed);
    lines.push(String::new());
    lines.push(summary);
    let mut out = lines.join("\n");
    push_findings(&mut out, findings, format);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::fixtures::*;

    #[test]
    fn groups_thousands() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000), "1,000");
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(thousands(-1_234), "-1,234");
    }

    #[test]
    fn table_shows_share_of_limit() {
        let r = report(vec![measurement("increment", 40_000_000, 5_000)]);
        let out = render(&r, &[], Format::Table);
        assert!(out.contains("increment"), "{out}");
        assert!(out.contains("40,000,000 (10%)"), "{out}");
        assert!(out.contains("5,000"), "{out}");
    }

    #[test]
    fn markdown_is_a_table() {
        let r = report(vec![measurement("a", 1, 1), measurement("b", 2, 2)]);
        let out = render(&r, &[], Format::Markdown);
        let lines: Vec<_> = out.lines().collect();
        assert!(lines[0].starts_with("| Call |"));
        assert!(lines[1].starts_with("|---|"));
        assert!(lines[2].starts_with("| a |"));
        assert!(lines[3].starts_with("| b |"));
    }

    #[test]
    fn markdown_escapes_pipes() {
        let r = report(vec![measurement("put | 4 KB", 1, 1)]);
        let out = render(&r, &[], Format::Markdown);
        assert!(out.contains("| put \\| 4 KB |"), "{out}");
        assert_eq!(markdown_cell("a\nb"), "a b");
    }

    #[test]
    fn errors_are_listed_under_the_table() {
        let mut m = measurement("boom", 1, 1);
        m.outcome = Outcome::Error {
            message: "Error(Contract, #1) with a long explanation".into(),
        };
        let r = report(vec![measurement("fine", 40_000_000, 5_000), m]);
        let out = render(&r, &[], Format::Table);
        assert!(out.contains("`boom` failed: Error(Contract, #1)"), "{out}");

        // The error did not widen any column: rows are no wider than the header.
        let lines: Vec<_> = out.lines().collect();
        let boom = lines.iter().find(|l| l.starts_with("boom")).unwrap();
        assert!(boom.ends_with('-'), "{out}");
        assert!(boom.len() <= lines[0].len(), "{out}");
        assert!(lines[1].len() <= lines[0].len(), "{out}");
    }

    #[test]
    fn markdown_lists_errors_under_the_table() {
        let mut m = measurement("boom", 1, 1);
        m.outcome = Outcome::Error {
            message: "trap".into(),
        };
        let out = render(&report(vec![m]), &[], Format::Markdown);
        assert!(out.contains("| boom | - | - |"), "{out}");
        assert!(out.contains("`boom` failed: trap"), "{out}");
    }

    #[test]
    fn changes_show_tenths_of_a_percent() {
        assert_eq!(change(7, 7), "7");
        assert_eq!(change(1_000, 1_003), "1,000 -> 1,003 (+0.3%)");
        assert_eq!(change(1_000, 999), "1,000 -> 999 (-0.1%)");
        assert_eq!(change(100_000, 99_999), "100,000 -> 99,999 (-0.0%)");
        assert_eq!(change(0, 5), "0 -> 5 (new)");
    }

    #[test]
    fn diff_shows_regressions_improvements_and_added_and_removed_calls() {
        let base = report(vec![
            measurement("a", 1_000_000, 1_000),
            measurement("same", 5, 5),
            measurement("gone", 1, 1),
        ]);
        let now = report(vec![
            measurement("a", 1_100_000, 900),
            measurement("same", 5, 5),
            measurement("added", 2, 2),
        ]);
        let out = render_diff(&base, &now, &[], Format::Table);
        assert!(out.contains("1,000,000 -> 1,100,000 (+10.0%)"), "{out}");
        assert!(out.contains("1,000 -> 900 (-10.0%)"), "{out}");
        assert!(out.contains("added (new)"), "{out}");
        assert!(out.contains("gone (removed)"), "{out}");
        assert!(
            out.contains("1 changed, 1 unchanged, 1 new, 1 removed"),
            "{out}"
        );
        let lines: Vec<_> = out.lines().collect();
        assert!(lines[0].starts_with("Call"), "{out}");
        assert!(lines[1].starts_with("a "), "{out}");
    }

    #[test]
    fn diff_lists_failures_under_the_table() {
        let base = report(vec![measurement("boom", 1, 1)]);
        let mut m = measurement("boom", 1, 1);
        m.outcome = Outcome::Error {
            message: "trap".into(),
        };
        let out = render_diff(&base, &report(vec![m]), &[], Format::Markdown);
        assert!(out.contains("| boom | - | - |"), "{out}");
        assert!(out.contains("`boom` failed: trap"), "{out}");
        assert!(out.contains("0 changed, 0 unchanged"), "{out}");
    }

    #[test]
    fn markdown_diff_is_a_table_and_json_is_the_current_report() {
        let base = report(vec![measurement("a", 1, 1)]);
        let now = report(vec![measurement("a", 2, 1)]);
        let md = render_diff(&base, &now, &[], Format::Markdown);
        assert!(md.starts_with("| Call |"), "{md}");
        assert!(md.contains("| a | 1 -> 2 (+100.0%) |"), "{md}");
        assert_eq!(
            render_diff(&base, &now, &[], Format::Json),
            render(&now, &[], Format::Json)
        );
    }

    #[test]
    fn findings_alone_are_one_per_line() {
        let findings = [
            Finding {
                kind: FindingKind::Failure,
                message: "`a` grew".into(),
            },
            Finding {
                kind: FindingKind::Warning,
                message: "`b` is close".into(),
            },
        ];
        assert_eq!(
            render_findings(&findings, Format::Table),
            "FAIL: `a` grew\nwarning: `b` is close\n"
        );
        assert_eq!(
            render_findings(&findings, Format::Markdown),
            "- FAIL: `a` grew\n- warning: `b` is close\n"
        );
        assert_eq!(render_findings(&[], Format::Table), "");
    }

    #[test]
    fn json_round_trips() {
        let r = report(vec![measurement("a", 1, 1)]);
        let out = render(&r, &[], Format::Json);
        assert_eq!(serde_json::from_str::<Report>(&out).unwrap(), r);
    }
}
