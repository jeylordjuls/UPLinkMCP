//! Pure HTML table and RFC 5545 iCalendar parsers for UP Diliman CRS.

use std::sync::OnceLock;

use regex::Regex;
use uplink_core::domain::{
    AcademicEvent, CampusNotice, ClassOffering, CourseSummary, NoticeLimit, PortError,
};

fn re_table() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<table[^>]*>(.*?)</table>").unwrap())
}

fn re_tr() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<tr[^>]*>(.*?)</tr>").unwrap())
}

fn re_th() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<th[^>]*>(.*?)</th>").unwrap())
}

fn re_td() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<td[^>]*>(.*?)</td>").unwrap())
}

fn re_tag() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<[^>]+>").unwrap())
}

fn re_ws() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+").unwrap())
}

fn re_announcement() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)<li[^>]*class=["'][^"']*announcement_item[^"']*["'][^>]*>(.*?)</li>"#)
            .unwrap()
    })
}

fn re_h2() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<h2[^>]*>(.*?)</h2>").unwrap())
}

fn re_time() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<time[^>]*>(.*?)</time>").unwrap())
}

fn clean_text(raw: &str) -> String {
    let without_tags = re_tag().replace_all(raw, " ");
    let decoded = decode_entities(&without_tags);
    re_ws().replace_all(decoded.trim(), " ").into_owned()
}

fn decode_entities(s: &str) -> String {
    let mut out = s
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#039;", "'");
    // Decode simple decimal numeric character references like `&#160;`.
    while let Some(start) = out.find("&#") {
        let rest = &out[start + 2..];
        let Some(end) = rest.find(';') else {
            break;
        };
        let digits = &rest[..end];
        let parsed = if let Some(hex) = digits
            .strip_prefix('x')
            .or_else(|| digits.strip_prefix('X'))
        {
            u32::from_str_radix(hex, 16).ok()
        } else {
            digits.parse::<u32>().ok()
        };
        if let Some(ch) = parsed.and_then(char::from_u32) {
            out.replace_range(start..start + 2 + end + 1, &ch.to_string());
        } else {
            break;
        }
    }
    out
}

fn row_cells(tr_html: &str) -> Vec<String> {
    re_td()
        .captures_iter(tr_html)
        .map(|c| clean_text(&c[1]))
        .collect()
}

fn table_headers(table_html: &str) -> Vec<String> {
    re_th()
        .captures_iter(table_html)
        .map(|c| clean_text(&c[1]))
        .collect()
}

/// Parse `/schedule/<term_id>/<query>` HTML into normalized class offerings.
pub fn parse_schedule_html(html: &str) -> Result<Vec<ClassOffering>, PortError> {
    if !html.to_ascii_lowercase().contains("<table") {
        return Err(PortError::SchemaDrift {
            detail: "schedule response contained no <table>".into(),
        });
    }

    let Some(table) = re_table().captures_iter(html).find(|cap| {
        let headers = table_headers(&cap[1]);
        headers.iter().any(|h| h.eq_ignore_ascii_case("Class Code"))
    }) else {
        // CRS renders an empty state or table without matching rows when no classes match.
        if html.to_ascii_lowercase().contains("no classes")
            || html.to_ascii_lowercase().contains("no results")
        {
            return Ok(Vec::new());
        }
        return Err(PortError::SchemaDrift {
            detail: "schedule table with `Class Code` header not found".into(),
        });
    };

    let mut offerings = Vec::new();
    for tr in re_tr().captures_iter(&table[1]) {
        let cells = row_cells(&tr[1]);
        if cells.len() < 9 {
            continue;
        }
        offerings.push(ClassOffering {
            class_code: cells[0].clone(),
            class_name: cells[1].clone(),
            credits: cells[2].clone(),
            schedule_instructor_mode: cells[3].clone(),
            remarks: cells[4].clone(),
            enlisting_unit: cells[5].clone(),
            slots: cells[6].clone(),
            demand: cells[7].clone(),
            restrictions: cells[8].clone(),
        });
    }
    Ok(offerings)
}

/// Parse `/course_catalog/index/<query>` HTML into normalized course summaries.
pub fn parse_course_catalog_html(html: &str) -> Result<Vec<CourseSummary>, PortError> {
    if !html.to_ascii_lowercase().contains("<table") {
        return Err(PortError::SchemaDrift {
            detail: "course catalog response contained no <table>".into(),
        });
    }

    let Some(table) = re_table().captures_iter(html).find(|cap| {
        let headers = table_headers(&cap[1]);
        headers
            .iter()
            .any(|h| h.to_ascii_lowercase().contains("course title"))
    }) else {
        if html.to_ascii_lowercase().contains("no courses")
            || html.to_ascii_lowercase().contains("no results")
        {
            return Ok(Vec::new());
        }
        return Err(PortError::SchemaDrift {
            detail: "course catalog table with `Course Title` header not found".into(),
        });
    };

    let mut courses = Vec::new();
    for tr in re_tr().captures_iter(&table[1]) {
        let cells = row_cells(&tr[1]);
        if cells.len() < 4 {
            continue;
        }
        courses.push(CourseSummary {
            code: cells[0].clone(),
            title: cells[1].clone(),
            description: cells[2].clone(),
            offering_unit: cells[3].clone(),
        });
    }
    Ok(courses)
}

/// Parse `/acadcal_public/index/iCalendar/<term_id>` RFC 5545 `.ics` feed.
pub fn parse_icalendar(ics: &str) -> Result<Vec<AcademicEvent>, PortError> {
    if !ics.contains("BEGIN:VCALENDAR") {
        return Err(PortError::SchemaDrift {
            detail: "calendar response missing BEGIN:VCALENDAR".into(),
        });
    }

    // Unfold RFC 5545 continuation lines (CRLF or LF followed by single space/tab).
    let mut unfolded: Vec<String> = Vec::new();
    for raw_line in ics.replace("\r\n", "\n").split('\n') {
        if let Some(cont) = raw_line
            .strip_prefix(' ')
            .or_else(|| raw_line.strip_prefix('\t'))
        {
            if let Some(prev) = unfolded.last_mut() {
                prev.push_str(cont);
            }
        } else {
            unfolded.push(raw_line.to_string());
        }
    }

    let mut events = Vec::new();
    let mut current: Option<AcademicEvent> = None;

    for line in unfolded {
        if line == "BEGIN:VEVENT" {
            current = Some(AcademicEvent {
                uid: String::new(),
                summary: String::new(),
                description: String::new(),
                start: String::new(),
                end: String::new(),
                categories: Vec::new(),
            });
            continue;
        }
        if line == "END:VEVENT" {
            if let Some(ev) = current.take() {
                events.push(ev);
            }
            continue;
        }
        let Some(ev) = current.as_mut() else {
            continue;
        };
        let Some((raw_key, raw_val)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key.split(';').next().unwrap_or(raw_key);
        let val = unescape_ics(raw_val);
        match key {
            "UID" => ev.uid = val,
            "SUMMARY" => ev.summary = val,
            "DESCRIPTION" => ev.description = val,
            "DTSTART" => ev.start = val,
            "DTEND" => ev.end = val,
            "CATEGORIES" => {
                ev.categories = raw_val
                    .split(',')
                    .map(|c| unescape_ics(c).trim().to_string())
                    .filter(|c| !c.is_empty())
                    .collect();
            }
            _ => {}
        }
    }

    Ok(events)
}

fn unescape_ics(raw: &str) -> String {
    raw.replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\n", "\n")
        .replace("\\N", "\n")
        .replace("\\\\", "\\")
}

/// Parse public announcements from `/auth/index/announcements`.
pub fn parse_announcements_html(
    html: &str,
    limit: NoticeLimit,
) -> Result<Vec<CampusNotice>, PortError> {
    let mut notices = Vec::new();
    for cap in re_announcement().captures_iter(html) {
        let block = &cap[1];
        let title = re_h2()
            .captures(block)
            .map(|c| clean_text(&c[1]))
            .unwrap_or_default();
        let posted_at = re_time()
            .captures(block)
            .map(|c| clean_text(&c[1]))
            .unwrap_or_default();
        // Remove the heading/timestamp from body text.
        let body_html = re_h2().replace(block, "");
        let body_html = re_time().replace(&body_html, "");
        let body = clean_text(&body_html)
            .strip_prefix("Posted on:")
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| clean_text(&body_html));

        if !title.is_empty() {
            notices.push(CampusNotice {
                title,
                posted_at,
                body,
            });
        }
        if notices.len() >= limit.get() {
            break;
        }
    }
    Ok(notices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_schedule_fixture() {
        let html = r#"
        <html><body><table>
          <tr>
            <th>Class Code</th><th>Class</th><th>Credits</th>
            <th>Schedule Instructor Mode of Delivery</th><th>Remarks</th>
            <th>Enlisting Unit</th><th>Available Slots / Total Slots</th>
            <th>Demand</th><th>Restrictions</th>
          </tr>
          <tr>
            <td>54582</td><td>CS 10 THR</td><td>3.0</td>
            <td>TTh 8:30-10AM lec AECH Seminar Room CONCEALED F2F</td>
            <td></td><td>DCS</td><td>9 / 15</td><td>6</td><td></td>
          </tr>
        </table></body></html>"#;

        let items = parse_schedule_html(html).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].class_code, "54582");
        assert_eq!(items[0].class_name, "CS 10 THR");
        assert_eq!(items[0].slots, "9 / 15");
    }

    #[test]
    fn parses_catalog_fixture() {
        let html = r#"
        <html><body>
          <table><tr><td>search form</td></tr></table>
          <table>
            <tr><th>Course code &amp; No.</th><th>Course Title</th><th>Course Description</th><th>Offering Unit</th></tr>
            <tr><td>CS 11</td><td>Computer Programming I</td><td>Basic Programming &amp; Logic</td><td>DCS, EEEI</td></tr>
          </table>
        </body></html>"#;

        let courses = parse_course_catalog_html(html).unwrap();
        assert_eq!(courses.len(), 1);
        assert_eq!(courses[0].code, "CS 11");
        assert_eq!(courses[0].description, "Basic Programming & Logic");
    }

    #[test]
    fn parses_icalendar_with_line_unfolding_and_escapes() {
        let ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\n\
UID:abc@crs.upd.edu.ph\r\n\
DTSTART;VALUE=DATE-TIME:20261113T000000Z\r\n\
DTEND;VALUE=DATE-TIME:20270226T235959Z\r\n\
SUMMARY:Deadline for Colleges\\, CSAPG \r\n Review\r\n\
DESCRIPTION:2nd Semester 2026-2027\r\n\
CATEGORIES:Regular,Second Semester AY 2026-2027,Deadline\r\n\
END:VEVENT\r\nEND:VCALENDAR\r\n";

        let events = parse_icalendar(ics).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].summary, "Deadline for Colleges, CSAPG Review");
        assert_eq!(events[0].categories.len(), 3);
    }

    #[test]
    fn parses_announcements_and_respects_limit() {
        let html = r#"<ul>
          <li class="announcement_item"><h2>Notice One</h2><span><strong>Posted on: <time>Dec 17, 2026</time></strong></span><p>Body &amp; text</p></li>
          <li class="announcement_item"><h2>Notice Two</h2><span><strong>Posted on: <time>Dec 18, 2026</time></strong></span><p>Second body</p></li>
        </ul>"#;

        let items = parse_announcements_html(html, NoticeLimit::parse(Some(1)).unwrap()).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Notice One");
        assert_eq!(items[0].posted_at, "Dec 17, 2026");
        assert_eq!(items[0].body, "Body & text");
    }

    #[test]
    fn malformed_payloads_return_schema_drift() {
        assert_eq!(
            parse_schedule_html("<html>oops</html>").unwrap_err().code(),
            "UPLINK_UPSTREAM_SCHEMA_DRIFT"
        );
        assert_eq!(
            parse_course_catalog_html("<html>oops</html>")
                .unwrap_err()
                .code(),
            "UPLINK_UPSTREAM_SCHEMA_DRIFT"
        );
        assert_eq!(
            parse_icalendar("not an ics").unwrap_err().code(),
            "UPLINK_UPSTREAM_SCHEMA_DRIFT"
        );
    }
}
