// Vigil
//
// Microservices Status Page
// Copyright: 2022, Valerian Saliou <valerian@valeriansaliou.name>
// License: Mozilla Public License v2.0 (MPL v2.0)

use std::sync::Arc;
use std::sync::RwLock;
use time;
use time::format_description::FormatDescriptionV3;

lazy_static! {
    pub static ref STORE: Arc<RwLock<Store>> = Arc::new(RwLock::new(Store {
        announcements: Vec::new(),
    }));
    pub static ref DATE_NOW_FORMATTER: FormatDescriptionV3<'static> =
        time::format_description::parse_borrowed::<3>(
            "[day padding:none] [month repr:short] [year], \
        [hour]:[minute]:[second] UTC[offset_hour sign:mandatory]:[offset_minute]"
        )
        .expect("invalid time format");
}

pub struct Store {
    pub announcements: Vec<Announcement>,
}

#[derive(Serialize)]
pub struct Announcement {
    pub id: String,
    pub title: String,
    pub text: String,
    pub date: Option<String>,
}
