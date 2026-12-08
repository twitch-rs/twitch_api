use color_eyre::eyre::{self, Context, bail, eyre};
use pulldown_cmark::{CowStr, Event, HeadingLevel, LinkType, Tag, TagEnd};

pub struct SimpleSectionDocument<'a> {
    pub sections: Vec<Section<'a>>,
}

impl<'a> SimpleSectionDocument<'a> {
    pub fn parse(events: impl Iterator<Item = Event<'a>>) -> eyre::Result<Self> {
        let mut events = events.skip_while(|e| {
            !matches!(
                e,
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                })
            )
        });
        let mut sections = Vec::new();
        while let Some(event) = events.next() {
            match event {
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    id: Some(id),
                    ..
                }) => {
                    sections.push(
                        Section::parse(&mut events).with_context(|| format!("Section #{id}"))?,
                    );
                }
                x => {
                    bail!("Expected h2, got {x:?}");
                }
            }
        }

        Ok(Self { sections })
    }
}

/// Represents the following section:
/// ```md
/// ## PrettyName {#anchor-name}
///
/// Description.
///
/// - [ItemName](item-link): Item description.
/// ```
pub struct Section<'a> {
    pub pretty_name: CowStr<'a>,
    // Anchor name and description not needed.
    pub items: Vec<SectionItem<'a>>,
}

impl<'a> Section<'a> {
    fn parse(events: &mut impl Iterator<Item = Event<'a>>) -> eyre::Result<Self> {
        let pretty_name = events.next_text()?;
        events.next_h2_end()?;
        // Description
        events.next_paragraph_start()?;
        events.forward_to_end(TagEnd::Paragraph)?;

        // Item list
        let mut items = Vec::new();
        events.next_list_start()?;
        loop {
            match events.next() {
                Some(Event::End(TagEnd::List(_))) => break,
                Some(Event::Start(Tag::Item)) => (),
                Some(x) => {
                    bail!("Expected end of list or next item, got {x:?}");
                }
                None => {
                    bail!("Expected end of list or next item, got EOF");
                }
            }
            items.push(SectionItem::parse(events)?);
        }

        Ok(Self { pretty_name, items })
    }
}

/// Represents a list item in a section:
/// ```md
/// [ItemName](item-link): Item description.
/// ```
pub struct SectionItem<'a> {
    pub name: String,
    pub link: CowStr<'a>,
    // Description not needed
}

impl<'a> SectionItem<'a> {
    fn parse(events: &mut impl Iterator<Item = Event<'a>>) -> eyre::Result<Self> {
        let link = events.next_link_start()?;
        let name = events.stringify_until(TagEnd::Link)?;
        // Description
        events.forward_to_end(TagEnd::Item)?;
        Ok(Self { name, link })
    }
}

pub trait EventIterExt<'a> {
    fn next_text(&mut self) -> eyre::Result<CowStr<'a>>;
    fn next_start(&mut self) -> eyre::Result<Tag<'a>>;
    fn next_end(&mut self, tag: TagEnd) -> eyre::Result<()>;
    fn next_inline_code(&mut self) -> eyre::Result<CowStr<'a>>;

    /// Forward to a heading of some level.
    ///
    /// If there is no further heading, `None` is returned.
    /// Otherwise, the `id` of the heading is returned (`Option<CowStr>`).
    fn forward_to_heading(&mut self, expected_level: HeadingLevel) -> Option<Option<CowStr<'a>>>;
    fn forward_to_end(&mut self, tag: TagEnd) -> eyre::Result<()>;

    fn stringify_until(&mut self, tag: TagEnd) -> eyre::Result<String>;

    fn next_h2_end(&mut self) -> eyre::Result<()> {
        self.next_end(TagEnd::Heading(HeadingLevel::H2))
    }

    fn next_paragraph_start(&mut self) -> eyre::Result<()> {
        match self.next_start()? {
            Tag::Paragraph => Ok(()),
            t => Err(eyre!("Expected Paragraph, got {t:?}")),
        }
    }
    fn next_list_start(&mut self) -> eyre::Result<()> {
        match self.next_start()? {
            Tag::List(_) => Ok(()),
            t => Err(eyre!("Expected List, got {t:?}")),
        }
    }
    fn next_item_start(&mut self) -> eyre::Result<()> {
        match self.next_start()? {
            Tag::Item => Ok(()),
            t => Err(eyre!("Expected Item, got {t:?}")),
        }
    }
    fn next_link_start(&mut self) -> eyre::Result<CowStr<'a>> {
        match self.next_start()? {
            Tag::Link { dest_url, .. } => Ok(dest_url),
            t => Err(eyre!("Expected Link, got {t:?}")),
        }
    }
}

impl<'a, T> EventIterExt<'a> for T
where T: Iterator<Item = Event<'a>>
{
    fn next_text(&mut self) -> eyre::Result<CowStr<'a>> {
        match self.next() {
            Some(Event::Text(t)) => Ok(t),
            Some(x) => Err(eyre!("Expected text, got {x:?}")),
            None => Err(eyre!("Expected text, got EOF")),
        }
    }

    fn next_start(&mut self) -> eyre::Result<Tag<'a>> {
        match self.next() {
            Some(Event::Start(t)) => Ok(t),
            Some(x) => Err(eyre!("Expected tag start, got {x:?}")),
            None => Err(eyre!("Expected tag start, got EOF")),
        }
    }

    fn next_end(&mut self, tag: TagEnd) -> eyre::Result<()> {
        match self.next() {
            Some(Event::End(t)) if t == tag => Ok(()),
            Some(x) => Err(eyre!("Expected end of {tag:?}, got {x:?}")),
            None => Err(eyre!("Expected tag start, got EOF")),
        }
    }

    fn next_inline_code(&mut self) -> eyre::Result<CowStr<'a>> {
        match self.next() {
            Some(Event::Code(c)) => Ok(c),
            Some(x) => Err(eyre!("Expected inline code, got {x:?}")),
            None => Err(eyre!("Expected inline code, got EOF")),
        }
    }

    fn forward_to_heading(&mut self, expected_level: HeadingLevel) -> Option<Option<CowStr<'a>>> {
        for it in self.by_ref() {
            if let Event::Start(Tag::Heading { level, id, .. }) = it
                && level == expected_level
            {
                return Some(id);
            }
        }
        None
    }

    fn forward_to_end(&mut self, tag: TagEnd) -> eyre::Result<()> {
        for it in self.by_ref() {
            if let Event::End(e) = it
                && e == tag
            {
                return Ok(());
            }
        }
        Err(eyre!("expected {tag:?}, but got EOF"))
    }

    // This is very naive and doesn't handle nested start tags.
    fn stringify_until(&mut self, tag: TagEnd) -> eyre::Result<String> {
        let mut buf = String::new();
        let mut link = None;
        for event in self.by_ref() {
            match event {
                Event::Start(Tag::Emphasis) | Event::End(TagEnd::Emphasis) => buf += "_",
                Event::SoftBreak => buf += " ",
                Event::Start(Tag::Link {
                    link_type: LinkType::Inline,
                    dest_url,
                    ..
                }) => {
                    if let Some(prev) = link.replace(dest_url) {
                        bail!("got nested link, new: {link:?}, old: {prev}");
                    }
                    buf += "[";
                }
                Event::End(TagEnd::Link) if tag != TagEnd::Link => {
                    let Some(link) = link.take() else {
                        bail!("got link end without a link");
                    };
                    buf += "](";
                    buf += &*link;
                    buf += ")";
                }
                Event::End(e) if e == tag => return Ok(buf),
                Event::End(_) => (), // Just ignore ends for now.
                Event::Text(s) => buf += &*s,
                x => {
                    bail!("unhandled {x:?} when waiting for end of {tag:?}");
                }
            }
        }
        Err(eyre!("Expected end of {tag:?}, but got EOF"))
    }
}
