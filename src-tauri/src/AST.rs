use serde::{Deserialize, Serialize};

pub use crate::parser::{MAX_INPUT_BYTES, ParseError, parse_optimized, parse_unoptimized};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceFaeFile {
    pub head_author: String,
    pub other_authors: Vec<String>,
    pub title: String,
    pub body: Vec<BodyItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyItem {
    SecondaryTitle(Title),
    TertiaryTitle(Title),
    Paragraph(Par),
    List(Ls),
    Reference(Ref),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Title {
    pub text: String,
    pub reference_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Par {
    pub text: String,
    pub link: Option<Link>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ls {
    pub ordered: bool,
    pub title: Option<String>,
    pub items: Vec<String>,
    pub link: Option<Link>,
    pub reference_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ref {
    pub text: String,
    pub reference_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub title: String,
    pub author: String,
}
