use clap::Args;

#[derive(clap::Parser)]
#[command(about = "Mahjong Elo Calculator")]
pub struct Cli {
    #[command(subcommand)]
    command: CliCommands,
}

impl Cli {
    pub fn command(&self) -> &CliCommands {
        &self.command
    }
}

#[derive(clap::Subcommand)]
pub enum CliCommands {
    #[command(about = "Create a new directory, and initialize a season in it")]
    New(NewArgs),
    #[command(about = "Initialize a new season in the current directory")]
    Init(InitArgs),
    #[command(alias = "ap", about = "Create a player")]
    AddPlayer(AddPlayerArgs),
    #[command(alias = "ag", about = "Register a game")]
    AddGame(AddGameArgs),
    #[command(alias = "dsp", about = "Display general information")]
    Display(DisplayArgs),
    #[command(alias = "ex", about = "Generate embed json template")]
    Export(ExportArgs),
    #[command(alias = "log", about = "Display the previous actions")]
    History(HistoryArgs),
    #[command(about = "Undo the last command")]
    Undo,
    #[command(about = "Redo the next command")]
    Redo,
}

#[derive(Args)]
pub struct NewArgs {
    #[arg(help = "Nameof the season")]
    name: String,
    #[arg(long, short, help = "Starting date (yyyy-mm-dd) [default: today]")]
    date: Option<String>,
    #[rustfmt::skip]
    #[arg(long, short, default_value_t = 1500, required = false, help = "Starting ELO of the new players")]
    elo: u16,
}

impl NewArgs {
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Args)]
pub struct InitArgs {
    #[arg(long, short, help = "Starting date (yyyy-mm-dd) [default: today]")]
    date: Option<String>,
    #[rustfmt::skip]
    #[arg(long, short, default_value_t = 1500, required = false, help = "Starting ELO of the new players")]
    elo: u16,
}

impl InitArgs {
    pub fn date(&self) -> &Option<String> {
        &self.date
    }

    pub fn elo(&self) -> &u16 {
        &self.elo
    }
}

impl From<&NewArgs> for InitArgs {
    fn from(value: &NewArgs) -> Self {
        InitArgs {
            date: value.date.to_owned(),
            elo: value.elo,
        }
    }
}

#[derive(Args)]
pub struct AddPlayerArgs {
    #[arg(help = "Player's name")]
    name: String,
}

impl AddPlayerArgs {
    pub fn name(&self) -> &String {
        &self.name
    }
}

#[derive(Args)]
pub struct AddGameArgs {
    #[arg(long, short, help = "Game date (yyyy-mm-dd) [default: today]")]
    date: Option<String>,
    #[arg(num_args = 4, help = "Players in order, first to last")]
    players: Vec<String>,
}

impl AddGameArgs {
    pub fn date(&self) -> &Option<String> {
        &self.date
    }

    pub fn players(&self) -> &[String] {
        &self.players
    }

    pub fn players_arr(&self) -> [String; 4] {
        self.players
            .clone()
            .try_into()
            .expect("there should be exactly four players")
    }
}

#[derive(Args)]
pub struct DisplayArgs {
    #[rustfmt::skip]
    #[arg(long, short, default_value_t = 0, help = "Last N games to display, 0 to display all")]
    count: u8,
}

impl DisplayArgs {
    pub fn count(&self) -> u8 {
        self.count
    }
}

fn parse_hex(s: &str) -> Result<u32, String> {
    let s = s.strip_prefix("0x").unwrap_or(s);
    let color = u32::from_str_radix(s, 16).map_err(|err| err.to_string())?;
    if color > 0xFFFFFF {
        Err("Color code cannot be greater than 0xFFFFFF".to_string())
    } else {
        Ok(color)
    }
}

#[derive(Args)]
pub struct ExportArgs {
    #[rustfmt::skip]
    #[arg(long, short = 'n', default_value_t = 1, help = "Last N games to export, 0 to get only the summary")]
    count: u8,
    #[arg(long, short, default_value_t = false, help = "Make game files inline")]
    inline: bool,
    #[rustfmt::skip]
    #[arg(long, short, default_value = "0x8D0404",value_parser = parse_hex, help = "Color of the margin (HEX)")]
    color: u32,
}

impl ExportArgs {
    pub fn count(&self) -> u8 {
        self.count
    }

    pub fn inline(&self) -> bool {
        self.inline
    }

    pub fn color(&self) -> u32 {
        self.color
    }
}

#[derive(Args)]
pub struct HistoryArgs {
    #[rustfmt::skip]
    #[arg(long, short = 'n', required = false, help = "Last N commands from history")]
    count: Option<usize>,
    #[arg(long, short, default_value_t = false, help = "Include `redo` branch")]
    all: bool,
}

impl HistoryArgs {
    pub fn count(&self) -> Option<usize> {
        self.count
    }

    pub fn all(&self) -> bool {
        self.all
    }
}
