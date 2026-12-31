use crate::{
    statics::{REQWEST, colors::PRIMARY_EMBED_COLOR},
    structs::pagination::Pagination,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use slashook::structs::components::{Component, Components, Container, MediaGallery, MediaGalleryItem, TextDisplay};
use std::fmt::{Display, Formatter, Result as FmtResult};

pub struct Scryfall;

impl Scryfall {
    pub async fn autocomplete<T: Display>(query: T) -> Result<Vec<String>> {
        let query = query.to_string();

        if query.len() < 2 {
            return Ok(Vec::with_capacity(0));
        }

        let results = REQWEST
            .get("https://api.scryfall.com/cards/autocomplete")
            .query(&[("q", query)])
            .header("user-agent", "yes")
            .send()
            .await?
            .json::<ScryfallAutocomplete>()
            .await?
            .data;

        Ok(results)
    }

    pub async fn query(query_params: ScryfallQueryParams) -> Result<ScryfallQuery> {
        let mut results = REQWEST
            .get("https://api.scryfall.com/cards/search")
            .query(&query_params)
            .header("user-agent", "yes")
            .send()
            .await?
            .json::<ScryfallQuery>()
            .await?;

        ensure!(!results.data.is_empty(), "No cards found.");

        // Hoist direct matches if ordered by name
        let pos = results.data.iter().position(|result| {
            let name = result.name.to_lowercase();
            let query_name = query_params.query.to_lowercase();
            name == query_name
        });

        if matches!(query_params.order, ScryfallOrder::Name)
            && let Some(pos) = pos
        {
            let element = results.data.remove(pos);
            results.data.insert(0, element);
        }

        Ok(results)
    }
}

#[derive(Deserialize, Debug)]
struct ScryfallAutocomplete {
    data: Vec<String>,
}

#[derive(Deserialize, Debug)]
pub struct ScryfallQuery {
    #[serde(default)]
    data: Vec<ScryfallCard>,
}

#[derive(Deserialize, Debug)]
struct ScryfallCard {
    name: String,
    id: String,
    scryfall_uri: String,
    set_name: String,
    set: String,
    scryfall_set_uri: String,
    collector_number: String,
    legalities: ScryfallLegalities,
}

#[derive(Deserialize, Debug)]
struct ScryfallLegalities {
    standard: ScryfallLegality,
    pioneer: ScryfallLegality,
    modern: ScryfallLegality,
    legacy: ScryfallLegality,
    vintage: ScryfallLegality,
    commander: ScryfallLegality,
    oathbreaker: ScryfallLegality,
    alchemy: ScryfallLegality,
    historic: ScryfallLegality,
    brawl: ScryfallLegality,
    competitivebrawl: ScryfallLegality,
    timeless: ScryfallLegality,
    pauper: ScryfallLegality,
    penny: ScryfallLegality,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
enum ScryfallLegality {
    Legal,
    NotLegal,
    Restricted,
    Banned,
}

impl ScryfallQuery {
    pub fn format_pagination<T: Display>(&self, command: T) -> Pagination {
        let pages = self
            .data
            .iter()
            .map(|result| {
                // Remove tracking parameter from URIs
                let scryfall_uri = result.scryfall_uri.replace("?utm_source=api", "");
                let scryfall_set_uri = result.scryfall_set_uri.replace("?utm_source=api", "");

                // Construct our own image URL because sometimes the API doesn't return `image_uris` in one of the objects for some reason
                let mut id_chars = result.id.chars();
                let image_url = format!(
                    "https://cards.scryfall.io/display/front/{}/{}/{}.webp",
                    id_chars.next().unwrap_or_default(),
                    id_chars.next().unwrap_or_default(),
                    result.id,
                );

                let format_legality = |legality: &ScryfallLegality| match legality {
                    ScryfallLegality::Legal => "Legal",
                    ScryfallLegality::NotLegal => "Not Legal",
                    ScryfallLegality::Restricted => "Restricted",
                    ScryfallLegality::Banned => "Banned",
                };

                let mut legalities = String::new();

                legalities += &format!("-# **Standard:** {}\n", format_legality(&result.legalities.standard));
                legalities += &format!("-# **Pioneer:** {}\n", format_legality(&result.legalities.pioneer));
                legalities += &format!("-# **Modern:** {}\n", format_legality(&result.legalities.modern));
                legalities += &format!("-# **Legacy:** {}\n", format_legality(&result.legalities.legacy));
                legalities += &format!("-# **Vintage:** {}\n", format_legality(&result.legalities.vintage));
                legalities += &format!("-# **Commander:** {}\n", format_legality(&result.legalities.commander));
                legalities += &format!("-# **Oathbreaker:** {}\n", format_legality(&result.legalities.oathbreaker));
                legalities += &format!("-# **Alchemy:** {}\n", format_legality(&result.legalities.alchemy));
                legalities += &format!("-# **Historic:** {}\n", format_legality(&result.legalities.historic));
                legalities += &format!("-# **Brawl:** {}\n", format_legality(&result.legalities.brawl));
                legalities += &format!("-# **Comp. Brawl:** {}\n", format_legality(&result.legalities.competitivebrawl));
                legalities += &format!("-# **Timeless:** {}\n", format_legality(&result.legalities.timeless));
                legalities += &format!("-# **Pauper:** {}\n", format_legality(&result.legalities.pauper));
                legalities += &format!("-# **Penny:** {}", format_legality(&result.legalities.penny));

                let title_text_display = TextDisplay::new(format!(
                    "### [{}]({})  •  [{} ({})]({})  —  #{}",
                    result.name,
                    scryfall_uri,
                    result.set_name,
                    result.set.to_uppercase(),
                    scryfall_set_uri,
                    result.collector_number,
                ));
                let media_gallery = MediaGallery::new().add_item(MediaGalleryItem::new(image_url));
                let legalities_text_display = TextDisplay::new(legalities);
                let container = Container::new()
                    .set_accent_color(PRIMARY_EMBED_COLOR)
                    .unwrap_or_default()
                    .add_component(title_text_display)
                    .add_component(media_gallery)
                    .add_component(legalities_text_display);

                Components::empty().add_component(container).0
            })
            .collect::<Vec<Vec<Component>>>();

        Pagination::new(command).add_section("Main", pages)
    }
}

#[derive(Serialize, Debug)]
pub struct ScryfallQueryParams {
    #[serde(rename = "q")]
    pub query: String,

    pub unique: ScryfallUnique,
    pub order: ScryfallOrder,
}

#[derive(Serialize, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ScryfallUnique {
    #[default]
    Cards,
    Art,
    Prints,
}

#[derive(Serialize, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ScryfallOrder {
    #[default]
    Name,

    Set,
    Released,
    Rarity,
    Color,
    Usd,
    Tix,
    Eur,
    Cmc,
    Power,
    Toughness,
    Edhrec,
    Penny,
    Artist,
    Review,
}

impl Display for ScryfallOrder {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let original = format!("{self:?}");

        write!(
            f,
            "{}",
            match self {
                Self::Usd | Self::Tix | Self::Eur | Self::Cmc | Self::Edhrec => original.to_uppercase(),
                _ => original,
            }
        )
    }
}

impl From<String> for ScryfallOrder {
    fn from(value: String) -> Self {
        let value = value.to_lowercase();

        match value.as_str() {
            "name" => Self::Name,
            "set" => Self::Set,
            "released" => Self::Released,
            "rarity" => Self::Rarity,
            "color" => Self::Color,
            "usd" => Self::Usd,
            "tix" => Self::Tix,
            "eur" => Self::Eur,
            "cmc" => Self::Cmc,
            "power" => Self::Power,
            "toughness" => Self::Toughness,
            "edhrec" => Self::Edhrec,
            "penny" => Self::Penny,
            "artist" => Self::Artist,
            "review" => Self::Review,
            _ => Default::default(),
        }
    }
}
