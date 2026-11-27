use serde::{Deserialize, Serialize};
use crate::json::Value;
use anyhow::Result;

#[derive(Deserialize, Serialize, Debug)]
pub struct HaversinePair {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl HaversinePair {
    pub fn from_json_value(json_value: &Value) -> Result<HaversinePair> {
        Ok(HaversinePair {
            x0: json_value["x0"].to_f64()?,
            y0: json_value["y0"].to_f64()?,
            x1: json_value["x1"].to_f64()?,
            y1: json_value["y1"].to_f64()?
        })
    }
}