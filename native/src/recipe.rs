use crate::effects::{Effect, EffectStep, Recipe};
use std::collections::HashMap;

/// Import the Java application's version 1 `.gkrecipe` Properties format.
pub fn load_java_recipe(text: &str) -> Result<Recipe, String> {
    let mut values = HashMap::<String, String>::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        values.insert(key.trim().to_owned(), value.trim().to_owned());
    }
    if values.get("recipe.version").map(String::as_str) != Some("1") {
        return Err("Unsupported Java recipe version".into());
    }
    let count: usize = values
        .get("effects.count")
        .ok_or("Java recipe has no effect count")?
        .parse()
        .map_err(|_| "Invalid Java recipe effect count")?;
    if count > 1000 {
        return Err("Java recipe contains too many effects".into());
    }
    let mut effects = Vec::with_capacity(count);
    for index in 0..count {
        let prefix = format!("effect.{index}.");
        let kind = values
            .get(&(prefix.clone() + "type"))
            .ok_or("Java recipe effect has no type")?;
        let seed = values
            .get(&(prefix.clone() + "seed"))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(42);
        let iterations = values
            .get(&(prefix.clone() + "iterations"))
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(1)
            .clamp(1, 10000);
        let params_count = values
            .get(&(prefix.clone() + "params.count"))
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(1000);
        let mut p = HashMap::<String, String>::new();
        for n in 0..params_count {
            let pp = format!("{prefix}param.{n}.");
            if let (Some(name), Some(value)) = (
                values.get(&(pp.clone() + "name")),
                values.get(&(pp + "value")),
            ) {
                p.insert(name.clone(), value.clone());
            }
        }
        let number =
            |name: &str, default: i32| p.get(name).and_then(|v| v.parse().ok()).unwrap_or(default);
        let boolean =
            |name: &str, default: bool| p.get(name).and_then(|v| v.parse().ok()).unwrap_or(default);
        let effect = match kind.as_str() {
            "DATA_AS_SOUND" => Effect::DataAsSound {
                blend: number("bitRateBlend", 5).clamp(1, 9) as u8,
                seed,
            },
            "FRACTAL_PIXEL_DISPERSE" => Effect::FractalPixelDisperse {
                amount: number("distortionAmount", 5).clamp(1, 100) as u8,
                seed,
            },
            "OFFSET_PIXEL_SORT" => Effect::OffsetPixelSort {
                brightness: number("renderBrightness", 5).clamp(1, 10) as u8,
                distortion: number("distortionAmount", 6).clamp(1, 10) as u8,
                scanlines: boolean("scanlines", false),
                seed,
            },
            "GENERIC_PIXEL_SORT_V1" => Effect::PixelSortV1 {
                threshold: number("brightness", 50).clamp(0, 255) as u8,
                length: (p
                    .get("distortionLength")
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.5)
                    * 10.0)
                    .round()
                    .clamp(1.0, 100.0) as u8,
                seed,
            },
            "HORIZONTAL_PIXEL_SORT" => Effect::HorizontalPixelSort {
                interval: number("interval", 75).clamp(1, 150) as u8,
                seed,
            },
            "PIXEL_SLICE" => Effect::PixelSlice {
                amount: number("distortionAmount", 6).clamp(1, 9) as u8,
                seed,
            },
            "RGB_SHIFT_FILTER" => Effect::RgbShiftFilter {
                mode: number("rgbShiftcolor", 0).clamp(0, 3) as u8,
                amount: number("rgbShiftAmount", 5).clamp(0, 100) as u8,
            },
            "BRIGHTNESS_FILTER" => Effect::BrightnessScale {
                amount: number("renderBrightness", 0).clamp(-10, 10) as i8,
            },
            "VERTICAL_PIXEL_GLITCH" => Effect::VerticalPixelGlitch {
                threshold: number("distortionAmount", 1).clamp(0, 255) as u8,
            },
            "BIT_SORT" => Effect::BitSort {
                horizontal_interval: number("bitSortHorizontalInterval", 1)
                    .unsigned_abs()
                    .clamp(1, 100) as u8,
                vertical_interval: number("bitSortVerticalInterval", 1)
                    .unsigned_abs()
                    .clamp(1, 100) as u8,
                distortion: number("bitSortDistortion", 30).clamp(0, 255) as u8,
            },
            other => return Err(format!("Unsupported Java effect type: {other}")),
        };
        effects.push(EffectStep {
            effect,
            iterations,
            selection: None,
            content_mask: Default::default(),
        });
    }
    Ok(Recipe { effects })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports_java_order_seed_params_and_iterations() {
        let text = "# Java Properties\nrecipe.version=1\neffects.count=1\neffect.0.type=BRIGHTNESS_FILTER\neffect.0.seed=99\neffect.0.iterations=3\neffect.0.params.count=1\neffect.0.param.0.name=renderBrightness\neffect.0.param.0.type=number\neffect.0.param.0.value=2\n";
        let recipe = load_java_recipe(text).unwrap();
        assert_eq!(recipe.effects.len(), 1);
        assert_eq!(recipe.effects[0].iterations, 3);
        assert_eq!(
            recipe.effects[0].effect,
            Effect::BrightnessScale { amount: 2 }
        );
    }
}
