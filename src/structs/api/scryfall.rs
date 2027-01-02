use crate::{
    statics::{EMOJIS, REQWEST, colors::PRIMARY_EMBED_COLOR},
    structs::pagination::Pagination,
    traits::Commas,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use slashook::{
    chrono::NaiveDate,
    structs::components::{
        Collapsible, CollapsibleItem, Component, Components, Container, MediaGallery, MediaGalleryItem, MenuActionItem,
        MenuActionItemStyle, OverflowMenu, OverflowMenuGroup, Section, TextDisplay,
    },
};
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
    scryfall_uri: String,
    set_name: String,
    set: String,
    scryfall_set_uri: String,
    collector_number: String,
    legalities: ScryfallLegalities,
    released_at: NaiveDate,
    card_faces: Option<Vec<ScryfallCardFace>>,
    oracle_text: Option<String>,
    image_uris: Option<ScryfallCardImageUris>,
    edhrec_rank: Option<u64>,
    penny_rank: Option<u64>,
    prices: ScryfallPrices,

    #[serde(default)]
    purchase_uris: Option<ScryfallPurchaseUris>,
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

#[derive(Deserialize, Debug)]
struct ScryfallCardFace {
    name: String,
    oracle_text: Option<String>,
    image_uris: Option<ScryfallCardImageUris>,
}

#[derive(Deserialize, Debug)]
struct ScryfallCardImageUris {
    display: String,
}

#[derive(Deserialize, Debug)]
struct ScryfallPrices {
    usd: Option<String>,
    usd_foil: Option<String>,
    usd_etched: Option<String>,
    eur: Option<String>,
    eur_foil: Option<String>,
    tix: Option<String>,
}

#[derive(Deserialize, Debug)]
struct ScryfallPurchaseUris {
    tcgplayer: String,
    cardmarket: String,
    cardhoarder: String,
}

impl ScryfallQuery {
    pub fn format_pagination<T: Display>(&self, command: T) -> Pagination {
        let pages = self
            .data
            .iter()
            .map(|result| {
                // Remove tracking parameter from URIs
                let scryfall_uri = result.scryfall_uri.split('?').next().unwrap_or_default();
                let scryfall_set_uri = result.scryfall_set_uri.split('?').next().unwrap_or_default();

                let released_at = result.released_at.and_hms_opt(0, 0, 0).unwrap_or_default().and_utc().timestamp();

                let mut ranks = vec![];
                if let Some(edhrec_rank) = &result.edhrec_rank {
                    ranks.push(format!("EDHREC #{}", edhrec_rank.commas()));
                }
                if let Some(penny_rank) = &result.penny_rank {
                    ranks.push(format!("Penny Dreadful #{}", penny_rank.commas()));
                }

                let header_text = format!(
                    "### [{}]({})  •  [{} ({})]({})  —  #{}\nReleased on <t:{}:D> (<t:{}:R>){}",
                    result.name,
                    scryfall_uri,
                    result.set_name,
                    result.set.to_uppercase(),
                    scryfall_set_uri,
                    result.collector_number,
                    released_at,
                    released_at,
                    if !ranks.is_empty() { format!("\n-# {}", ranks.join("  •  ")) } else { "".into() },
                );

                let emojis = EMOJIS.get().unwrap();
                let legalities = [
                    ("Standard", &result.legalities.standard),
                    ("Pioneer", &result.legalities.pioneer),
                    ("Modern", &result.legalities.modern),
                    ("Legacy", &result.legalities.legacy),
                    ("Vintage", &result.legalities.vintage),
                    ("Commander", &result.legalities.commander),
                    ("Oathbreaker", &result.legalities.oathbreaker),
                    ("Alchemy", &result.legalities.alchemy),
                    ("Historic", &result.legalities.historic),
                    ("Brawl", &result.legalities.brawl),
                    ("Comp. Brawl", &result.legalities.competitivebrawl),
                    ("Timeless", &result.legalities.timeless),
                    ("Pauper", &result.legalities.pauper),
                    ("Penny", &result.legalities.penny),
                ]
                .map(|(legality_type, legality)| {
                    let (emoji_name, emoji_fallback, legality_label) = match legality {
                        ScryfallLegality::Legal => ("aeon_circle_green", "🟢", "Legal"),
                        ScryfallLegality::NotLegal => ("aeon_circle_white", "⚪", "Not Legal"),
                        ScryfallLegality::Restricted => ("aeon_circle_orange", "🟡", "Restricted"),
                        ScryfallLegality::Banned => ("aeon_circle_red", "🔴", "Banned"),
                    };

                    format!("{}  {}  —  {}", emojis.get(emoji_name, emoji_fallback).mention(), legality_type, legality_label)
                })
                .join("\n");

                let mut prices = vec![];
                if let Some(usd) = &result.prices.usd {
                    prices.push(format!("${}", usd.commas()));
                }
                if let Some(usd_foil) = &result.prices.usd_foil {
                    prices.push(format!("${} (Foil)", usd_foil.commas()));
                }
                if let Some(usd_etched) = &result.prices.usd_etched {
                    prices.push(format!("${} (Etched)", usd_etched.commas()));
                }
                if let Some(eur) = &result.prices.eur {
                    prices.push(format!("€{}", eur.commas()));
                }
                if let Some(eur_foil) = &result.prices.eur_foil {
                    prices.push(format!("€{} (Foil)", eur_foil.commas()));
                }
                if let Some(tix) = &result.prices.tix {
                    prices.push(format!("{} TIX", tix.commas()));
                }

                let mut container = Container::new().set_accent_color(PRIMARY_EMBED_COLOR).unwrap_or_default();

                let header_text_display = TextDisplay::new(header_text);

                if let Some(purchase_uris) = &result.purchase_uris {
                    let mut overflow_menu = OverflowMenu::new();

                    if !prices.is_empty() {
                        let menu_action_items = prices
                            .iter()
                            .enumerate()
                            .map(|(index, price)| MenuActionItem::new(price).set_id("scryfall", index).set_disabled(true))
                            .collect();
                        let overflow_menu_group = OverflowMenuGroup::new().set_items(menu_action_items);
                        overflow_menu = overflow_menu.add_group(overflow_menu_group);
                    }

                    let menu_action_items = [
                        ("TCGplayer", &purchase_uris.tcgplayer),
                        ("Cardmarket", &purchase_uris.cardmarket),
                        ("Cardhoarder", &purchase_uris.cardhoarder),
                    ]
                    .iter()
                    .map(|(site, url)| MenuActionItem::new(site).set_style(MenuActionItemStyle::LINK).set_url(url))
                    .collect();
                    let overflow_menu_group = OverflowMenuGroup::new().set_label("Purchase").set_items(menu_action_items);
                    overflow_menu = overflow_menu.add_group(overflow_menu_group);

                    let header_section = Section::new().add_component(header_text_display).set_accessory(overflow_menu);
                    container = container.add_component(header_section);
                } else {
                    container = container.add_component(header_text_display);
                }

                let mut media_gallery = MediaGallery::new();

                let create_media_gallery_item = |name: &String, oracle_text: &Option<String>, image_uris: &ScryfallCardImageUris| {
                    let item_description = oracle_text.as_deref().unwrap_or(name);
                    MediaGalleryItem::new(&image_uris.display).set_description(item_description)
                };

                if let Some(image_uris) = &result.image_uris {
                    let item = create_media_gallery_item(&result.name, &result.oracle_text, image_uris);
                    media_gallery = media_gallery.add_item(item);
                }

                if let Some(card_faces) = &result.card_faces {
                    for card_face in card_faces {
                        if let Some(image_uris) = &card_face.image_uris {
                            let item = create_media_gallery_item(&card_face.name, &card_face.oracle_text, image_uris);
                            media_gallery = media_gallery.add_item(item);
                        }
                    }
                }

                container = container.add_component(media_gallery);

                let legalities_text_display = TextDisplay::new(legalities);
                let collapsible_item = CollapsibleItem::new("Legalities")
                    .set_description("Show this card's legalities")
                    .add_component(legalities_text_display);
                let collapsible = Collapsible::new().add_item(collapsible_item);
                container = container.add_component(collapsible);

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
