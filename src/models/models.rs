use serde::{Serialize, Deserialize};
use std::str::FromStr;

#[derive(Serialize, Deserialize)]
pub struct Purchase {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub cost: String,
    pub status: PurchaseStatus,
}

#[derive(Serialize, Deserialize)]
pub enum PurchaseStatus {
    Planned,
    Bought,
    Cancelled,
}

impl ToString for PurchaseStatus {
    fn to_string(&self) -> String {
        match self {
            PurchaseStatus::Planned => "Planned",
            PurchaseStatus::Bought => "Bought",
            PurchaseStatus::Cancelled => "Cancelled",
        }
        .to_string()
    }
}

impl FromStr for PurchaseStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Planned" => Ok(PurchaseStatus::Planned),
            "Bought" => Ok(PurchaseStatus::Bought),
            "Cancelled" => Ok(PurchaseStatus::Cancelled),
            _ => Err(()),
        }
    }
}

