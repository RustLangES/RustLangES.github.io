mod head_information;
mod header;
mod icons;

pub use head_information::HeadInformation;
pub use header::Header;
pub use icons::{
    CloudflareIcon, DiscordIcon, GithubIcon, LinkedinIcon, LocationIcon, NextIcon, TelegramIcon,
    TwitterIcon,
};

pub mod ad_section;
pub mod agenda;
pub mod became_sponsor;
pub mod carousel;
pub mod challenges;
pub mod channels;
pub mod community_avatars;
pub mod community_card;
pub mod community_project;
pub mod contributor_card;
pub mod contributors;
pub mod footer;
pub mod join_button;
pub mod join_dialog;
pub mod join_link;
pub mod next_events;
pub mod on_site_events;
pub mod other_communities;
pub mod our_community;
pub mod our_sponsors;
pub mod photo_card;
pub mod project_card;
pub mod ranking;
pub mod resource_card;
pub mod resource_explorer;
pub mod resources;
pub mod sponsor_block;
pub mod stay_up_date;
pub mod under_construction_button;
pub mod why_rust;

const BOOK_PATH: &str = "https://book.rustlang-es.org/";
const JOIN_PATH: &str = "https://discord.rustlang-es.org/";
const GITHUB_PATH: &str = "https://github.com/RustLangES";
const LINKEDIN_PATH: &str = "https://www.linkedin.com/company/rustlanges";
const TELEGRAM_PATH: &str = "https://t.me/rust_es";
