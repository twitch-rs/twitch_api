use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fmt::Write,
};

use crate::collect_endpoints::markdown::{EventIterExt, SimpleSectionDocument};

use super::rustdoc::ParsedEventsubRustdoc;
use color_eyre::eyre::{Context, Result, bail, eyre};
use pulldown_cmark::{Event, HeadingLevel, Options, TagEnd};

pub fn make_overview(raw: &str, rustdoc: &ParsedEventsubRustdoc) -> Result<String> {
    let doc = SimpleSectionDocument::parse(pulldown_cmark::Parser::new_ext(
        raw,
        pulldown_cmark::Options::all(),
    ))?;
    let mut categories = BTreeMap::<_, Vec<_>>::new();
    let mut urls = HashSet::new();
    for item in doc.sections.iter().flat_map(|f| f.items.iter()) {
        let (page, anchor) = item
            .link
            .split_once('#')
            .ok_or_else(|| eyre!("no anchor in link: {}", item.link))?;
        urls.insert(page);
        let category = anchor.split_once('-').map_or(anchor, |a| a.0);
        categories.entry(category).or_default().push(item);
    }

    let mut name_to_data = HashMap::new();
    for url in urls {
        name_to_data.extend(collect_subscription_data(url).with_context(|| url.to_owned())?);
    }

    struct EventSubEntry {
        name: String,
        subscription_link: Option<String>,
        payload_link: Option<String>,
        ty: String,
    }

    let mut doc = String::new();
    for (category, subscriptions) in categories.into_iter() {
        let implemented = rustdoc.types.get(category);
        let is_implemented = |sub: &str, payload: &str| {
            if let Some(types) = implemented {
                types.contains(sub) && types.contains(payload)
            } else {
                false
            }
        };

        let mut resolved = subscriptions
            .iter()
            .map(|sub| {
                let sub_id = sub
                    .link
                    .split_once('#')
                    .map(|l| l.1)
                    .ok_or_else(|| eyre!("bad link: {}", sub.link))?;
                let Some(data) = name_to_data.get(sub_id) else {
                    bail!("missing data for {sub_id}");
                };
                let sub_name = data.struct_name();
                let payload_name = format!("{sub_name}Payload");
                let fmt_name = |n: &str| {
                    if n.len() < 40 {
                        format!("`{n}`")
                    } else {
                        format!("<span style=\"font-size: 0.9em\">`{n}`</span>")
                    }
                };
                let version = if data.is_numeric_version() {
                    format!("v{}", data.version)
                } else {
                    data.version.to_string()
                };

                let name = format!(
                    "[{}]({}) ({version})",
                    fmt_name(&data.name),
                    sub.link.replacen(".md", "", 1)
                );
                if is_implemented(&sub_name, &payload_name) {
                    Ok(EventSubEntry {
                        name,
                        subscription_link: Some(format!("[{sub_name}]({category}::{sub_name})")),
                        payload_link: Some(format!("[{payload_name}]({category}::{payload_name})")),
                        ty: data.name.clone(),
                    })
                } else {
                    println!(
                        "[EventSub]: missing {} ({sub_name}/{payload_name})",
                        data.name
                    );
                    Ok(EventSubEntry {
                        name,
                        subscription_link: None,
                        payload_link: None,
                        ty: data.name.clone(),
                    })
                }
            })
            .collect::<Result<Vec<_>>>()?;
        resolved.sort_by(|a, b| a.ty.cmp(&b.ty));

        let n_implemented = resolved
            .iter()
            .filter(|it| it.payload_link.is_some() && it.subscription_link.is_some())
            .count();
        let n_items = resolved.len();
        let indicator = super::indicator_for(n_implemented, n_items);

        write!(
            &mut doc,
            r#"//! <details><summary style="cursor: pointer"><code style="color: var(--link-color)">{category}.*</code> {indicator} {n_implemented}/{n_items}</summary>
//!
//! | Name | Subscription<br>Payload |
//! |---|:---|
"#
        )?;
        for EventSubEntry {
            name,
            subscription_link,
            payload_link,
            ..
        } in resolved
        {
            writeln!(
                &mut doc,
                "//! | {name} | {}<br>{} |",
                subscription_link.as_deref().unwrap_or("-"),
                payload_link.as_deref().unwrap_or("-")
            )?;
        }
        doc.push_str("//!\n//! </details>\n//!\n");
    }

    Ok(doc)
}

fn append_pascal(pascal: &mut String, s: &str) {
    for part in s.split('_') {
        pascal.push(part.chars().next().unwrap_or('?').to_ascii_uppercase());
        pascal.push_str(&part[1..]);
    }
}

/// Documentation for a single subscription. This has the format
///
/// ```markdown
/// ## Heading {#id}
///
/// Description.
///
/// ### Subscription
///
/// - Type: `a.b.c`
/// - Version: `1`
/// - Transports: Webhook, WebSocket, Conduit
///
/// ### A lot of other H3s
/// ```
#[derive(Debug)]
struct EventSubSubscriptionData {
    /// e.g. "automod.message.hold"
    name: String,
    /// e.g. "1"
    version: String,
}

fn collect_subscription_data(page: &str) -> Result<HashMap<String, EventSubSubscriptionData>> {
    let res = ureq::get(page).call()?.into_string()?;
    let mut iter = pulldown_cmark::Parser::new_ext(&res, Options::all());
    let mut subs = HashMap::new();
    while let Some(id) = iter.forward_to_heading(HeadingLevel::H2) {
        let Some(id) = id else {
            bail!("h2 without an id");
        };
        if &*id == "contents" {
            continue;
        }

        while iter.forward_to_heading(HeadingLevel::H3).is_some() {
            let heading_name = iter.stringify_until(TagEnd::Heading(HeadingLevel::H3))?;
            if heading_name == "Subscription" {
                let data = find_subscription(&mut iter)?;
                if let Some(prev) = subs.insert(id.clone().into(), data) {
                    bail!("duplicate entry of {id}, prev: {prev:?}");
                }
                break;
            }
        }
    }
    Ok(subs)
}

fn find_subscription<'a>(
    iter: &mut impl Iterator<Item = Event<'a>>,
) -> Result<EventSubSubscriptionData> {
    iter.next_list_start()?;
    let mut name = None;
    let mut version = None;
    loop {
        iter.next_item_start()?;
        let start = iter.next_text()?;
        match &*start {
            "Type: " => {
                if let Some(prev) = name.replace(iter.next_inline_code()?.into()) {
                    bail!("duplicate type, prev: {prev:?}");
                }
            }
            "Version: " => {
                if let Some(prev) = version.replace(iter.next_inline_code()?.into()) {
                    bail!("duplicate version, prev: {prev:?}");
                }
            }
            _ => (),
        }
        if name.is_some() && version.is_some() {
            break;
        }
        iter.forward_to_end(TagEnd::Item)?;
    }

    Ok(EventSubSubscriptionData {
        name: name.unwrap(),
        version: version.unwrap(),
    })
}

impl EventSubSubscriptionData {
    pub fn struct_name(&self) -> String {
        let mut parts = self.name.split('.');
        let mut buf = String::new();

        let first = parts.next().expect("EventSub name");
        let second = parts.next().expect("EventSub topic without '.'");

        if !second.starts_with(first) {
            append_pascal(&mut buf, first);
        }
        append_pascal(&mut buf, second);
        for part in parts {
            append_pascal(&mut buf, part);
        }

        if self.is_numeric_version() {
            buf.push('V');
            buf.push_str(&self.version);
        } else {
            append_pascal(&mut buf, &self.version); // most likely 'beta'
        }

        buf
    }

    pub fn is_numeric_version(&self) -> bool { self.version.chars().all(|it| it.is_numeric()) }
}
