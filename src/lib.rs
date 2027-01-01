use mitos_plugin::{PickerAction, PickerItem, Plugin, TextEdit, TextObject};

struct Heading<'a> {
    depth: usize,
    title: &'a str,
    line: u32,
    start: u32,
    body: u32,
}

fn headings(text: &str) -> Vec<Heading<'_>> {
    let mut result = Vec::new();
    let mut offset = 0;
    let mut fence = None;
    for (number, line) in (1..).zip(text.split_inclusive('\n')) {
        let start = offset;
        offset += line.chars().count() as u32;
        let trimmed = line.trim_start_matches(' ');
        if line.len() - trimmed.len() > 3 {
            continue;
        }
        if let Some((marker, count)) = fence {
            if trimmed.chars().take_while(|c| *c == marker).count() >= count
                && trimmed.trim_start_matches(marker).trim().is_empty()
            {
                fence = None;
            }
            continue;
        }
        if let Some(marker @ ('~' | '\x60')) = trimmed.chars().next() {
            let count = trimmed.chars().take_while(|c| *c == marker).count();
            if count >= 3 {
                fence = Some((marker, count));
            }
            continue;
        }
        let depth = trimmed.bytes().take_while(|b| *b == b'#').count();
        if !(1..=6).contains(&depth) || !trimmed[depth..].starts_with([' ', '\t']) {
            continue;
        }
        let title = trimmed[depth..].trim();
        if !title.is_empty() {
            result.push(Heading {
                depth,
                title,
                line: number,
                start,
                body: offset,
            });
        }
    }
    result
}

fn setup(editor: &mut Plugin) {
    editor
        .command("headings", "Jump to a heading", |ctx, _| {
            let root = ctx.workspace_root()?;
            let path = ctx
                .document()
                .info()
                .and_then(|i| i.path)
                .ok_or("Save this document first")?;
            let file = path
                .strip_prefix(&root)
                .and_then(|p| p.strip_prefix(['/', '\\']))
                .ok_or("Open a Markdown file inside your workspace")?;
            let text = ctx.document().contents()?;
            let list = headings(&text);
            if list.is_empty() {
                return ctx.ui().message("No headings");
            }
            ctx.ui().pick(
                "Headings",
                list.into_iter().take(200).map(|h| {
                    let title: String = h
                        .title
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(160)
                        .collect();
                    let label = format!("{} {title}  ·  {}", "#".repeat(h.depth), h.line);
                    (
                        PickerItem::new(h.line.to_string(), label).location(file, Some(h.line)),
                        PickerAction::open_file(file, Some(h.line)),
                    )
                }),
            )
        })
        .language("markdown");
    editor
        .command(
            "toc",
            "Insert a table of contents above this line",
            |ctx, _| {
                let doc = ctx.document();
                let text = doc.contents()?;
                let mut anchors = std::collections::BTreeSet::new();
                let mut toc = String::new();
                for h in headings(&text) {
                    let base: String = h
                        .title
                        .to_lowercase()
                        .chars()
                        .filter(|c| c.is_alphanumeric() || " -_".contains(*c))
                        .map(|c| if c == ' ' { '-' } else { c })
                        .collect();
                    if base.is_empty() {
                        continue;
                    }
                    let mut slug = base.clone();
                    for suffix in 1.. {
                        if anchors.insert(slug.clone()) {
                            break;
                        }
                        slug = format!("{base}-{suffix}");
                    }
                    let title = h.title.replace('[', r"\[").replace(']', r"\]");
                    toc += &format!("{}- [{title}](#{slug})\n", "  ".repeat(h.depth - 1));
                }
                if toc.is_empty() {
                    return ctx.ui().message("No headings");
                }
                let mut pos = doc.position(ctx.selection().cursor()?)?;
                pos.column = 0;
                let at = doc.offset(pos)?;
                doc.edit(&[TextEdit::new(at..at, toc)])
            },
        )
        .language("markdown");
    editor.language("markdown").text_object('h', |ctx| {
        let text = ctx.document().contents()?;
        let list = headings(&text);
        let end = text.chars().count() as u32;
        Ok(list
            .iter()
            .take(512)
            .enumerate()
            .filter_map(|(i, h)| {
                let next = list[i + 1..]
                    .iter()
                    .find(|n| n.depth <= h.depth)
                    .map_or(end, |n| n.start);
                (h.body < next).then(|| TextObject::new(h.body..next, h.start..next))
            })
            .collect())
    });
}
mitos_plugin::export!(setup);
