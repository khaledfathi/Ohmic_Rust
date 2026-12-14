use crate::ohm_calc::{self, KnownPair};
use clap::{error::ErrorKind, *};

#[derive(Parser, Debug)]
#[command(
    version,
    about,
    allow_negative_numbers = true,
    disable_version_flag = true
)]
struct Cli {
    #[arg(value_name = "BAND1", value_parser=["v","i","r","p"] , help="not repeated")]
    band1: String,

    #[arg(value_name = "VALUE", allow_negative_numbers = true, help = "value 1")]
    value1: f64,

    #[arg(value_name = "BAND2", value_parser=["v","i","r","p"], help="not repated") ]
    band2: String,

    #[arg(value_name = "VALUE", allow_negative_numbers = true, help = "value 2")]
    value2: f64,

    #[arg(short, long , action=clap::ArgAction::Version, help="Print version")]
    version: (),
}

impl Cli {
    fn input(&self) -> Result<KnownPair, clap::Error> {
        if self.band1 == self.band2 {
            return Err(Cli::command().error(
                ErrorKind::ArgumentConflict,
                "BAND1 and BAND2 must be different",
            ));
        }

        let bands = (self.band1.as_str(), self.band2.as_str());
        let (value1, value2) = (self.value1, self.value2);

        Ok(match bands {
            ("i", "v") => KnownPair::IV(value1, value2),
            ("v", "i") => KnownPair::IV(value2, value1),
            ("v", "r") => KnownPair::VR(value1, value2),
            ("r", "v") => KnownPair::VR(value2, value1),
            ("v", "p") => KnownPair::VP(value1, value2),
            ("p", "v") => KnownPair::VP(value2, value1),
            ("i", "r") => KnownPair::IR(value1, value2),
            ("r", "i") => KnownPair::IR(value2, value1),
            ("r", "p") => KnownPair::RP(value1, value2),
            ("p", "r") => KnownPair::RP(value2, value1),
            ("i", "p") => KnownPair::IP(value1, value2),
            ("p", "i") => KnownPair::IP(value2, value1),
            _ => unreachable!("two different bands fill exactly two slots"),
        })
    }
}
pub fn run() {
    let input = Cli::parse().input().unwrap_or_else(|e| e.exit());
    let res = ohm_calc::OhmCalculator { known_pair: input }.calc();
    match res {
        Ok(ohm_result) => {
            ohm_result.display();
        }
        Err(error) => {
            println!("Error : {error}");
        }
    }
}
