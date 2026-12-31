use crate::structs::{
    api::scryfall::{Scryfall, ScryfallOrder, ScryfallQueryParams, ScryfallUnique},
    command::AeonCommand,
    command_context::{AeonCommandContext, AeonCommandInput},
};
use slashook::{
    command,
    commands::{Command as SlashookCommand, CommandInput, CommandResponder},
    structs::interactions::{ApplicationCommandOptionChoice, IntegrationType, InteractionContextType, InteractionOptionType},
};
use std::sync::{Arc, LazyLock};

pub static COMMAND: LazyLock<AeonCommand> = LazyLock::new(|| {
    AeonCommand::new("scryfall", &["scry"]).set_main(|ctx: Arc<AeonCommandContext>| async move {
        let query = ctx.get_string_arg("query", 0, true)?;
        let show_prints = ctx.get_string_arg("show-prints", 0, true).unwrap_or_default().to_lowercase();
        let order = ctx.get_string_arg("order", 0, true).ok();

        let query_params = ScryfallQueryParams {
            query,
            unique: match show_prints.as_str() {
                "art" => ScryfallUnique::Art,
                "prints" => ScryfallUnique::Prints,
                _ => Default::default(),
            },
            order: order.map(ScryfallOrder::from).unwrap_or_default(),
        };
        let results = Scryfall::query(query_params).await?;

        ctx.respond(results.format_pagination("scryfall").save().await?, false).await
    })
});

pub fn get_slashook_command() -> SlashookCommand {
    #[command(
        name = COMMAND.name.clone(),
        description = "Queries a Magic: The Gathering card from Scryfall.",
        integration_types = [IntegrationType::GUILD_INSTALL, IntegrationType::USER_INSTALL],
        contexts = [InteractionContextType::GUILD, InteractionContextType::BOT_DM, InteractionContextType::PRIVATE_CHANNEL],
        options = [
			{
				name = "query",
				description = "The query",
				option_type = InteractionOptionType::STRING,
				required = true,
				autocomplete = true,
			},
			{
				name = "show-prints",
				description = "Whether to show prints instead of unique cards",
				option_type = InteractionOptionType::STRING,
				choices = [
					ApplicationCommandOptionChoice::new("Unique Art Only", "art"),
					ApplicationCommandOptionChoice::new("All Prints", "prints"),
				],
			},
			{
				name = "order",
				description = "The order of the results",
				option_type = InteractionOptionType::STRING,
				choices = [
					ApplicationCommandOptionChoice::new(ScryfallOrder::Name, ScryfallOrder::Name.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Set, ScryfallOrder::Set.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Released, ScryfallOrder::Released.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Rarity, ScryfallOrder::Rarity.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Color, ScryfallOrder::Color.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Usd, ScryfallOrder::Usd.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Tix, ScryfallOrder::Tix.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Eur, ScryfallOrder::Eur.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Cmc, ScryfallOrder::Cmc.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Power, ScryfallOrder::Power.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Toughness, ScryfallOrder::Toughness.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Edhrec, ScryfallOrder::Edhrec.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Penny, ScryfallOrder::Penny.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Artist, ScryfallOrder::Artist.to_string()),
					ApplicationCommandOptionChoice::new(ScryfallOrder::Review, ScryfallOrder::Review.to_string()),
				],
			},
		],
    )]
    async fn func(input: CommandInput, res: CommandResponder) {
        if input.is_autocomplete() {
            let focused = input.focused.as_deref().unwrap_or_default();
            let value = input.args.get(focused).and_then(|option_value| option_value.as_string()).unwrap_or_default();

            let results = Scryfall::autocomplete(value).await?;
            let option_choices = results.iter().map(|result| ApplicationCommandOptionChoice::new(result, result.clone())).collect();

            return res.autocomplete(option_choices).await?;
        }

        COMMAND.run(AeonCommandInput::ApplicationCommand(Box::new(input), res)).await?;
    }

    func
}
