use std::{
    env, fs::{self, File}, io::{BufWriter, Write}, path::{Path, PathBuf},
};

use anyhow::{anyhow, bail, Context, Result};
use serde::Serialize;
use serde_json::{
    Map as JsonMap,
    Number as JsonNumber,
    Value as JsonValue,
};
use serde_yaml::Value as YamlValue;

fn yaml_to_json(value: YamlValue) -> Result<JsonValue> {
    match value {
        YamlValue::Null => Ok(JsonValue::Null),
        YamlValue::Bool(value) => Ok(JsonValue::Bool(value)),

        YamlValue::Number(value) => {
            let number = if let Some(value) = value.as_i64() {
                JsonNumber::from(value)
            } else if let Some(value) = value.as_u64() {
                JsonNumber::from(value)
            } else if let Some(value) = value.as_f64() {
                JsonNumber::from_f64(value)
                    .ok_or_else(|| anyhow!("non-finite floating-point number"))?
            } else {
                bail!("unsupported numeric value");
            };

            Ok(JsonValue::Number(number))
        }

        YamlValue::String(value) => Ok(JsonValue::String(value)),

        YamlValue::Sequence(values) => {
            let values = values
                .into_iter()
                .map(yaml_to_json)
                .collect::<Result<Vec<_>>>()?;

            Ok(JsonValue::Array(values))
        }

        YamlValue::Mapping(mapping) => {
            let has_only_string_keys = mapping
                .keys()
                .all(|key| matches!(key, YamlValue::String(_)));

            if has_only_string_keys {
                let mut object = JsonMap::new();

                for (key, value) in mapping {
                    let YamlValue::String(key) = key else {
                        unreachable!();
                    };

                    object.insert(key, yaml_to_json(value)?);
                }

                Ok(JsonValue::Object(object))
            } else {
                let mut entries = Vec::with_capacity(mapping.len());

                for (key, value) in mapping {
                    entries.push(serde_json::json!({
                        "key": yaml_to_json(key)?,
                        "value": yaml_to_json(value)?,
                    }));
                }

                Ok(serde_json::json!({
                    "$map": entries,
                }))
            }
        }

        YamlValue::Tagged(tagged) => Ok(serde_json::json!({
            "$tag": tagged.tag.to_string(),
            "$value": yaml_to_json(tagged.value)?,
        })),
    }
}

fn serialize_as_json<T>(value: T) -> Result<JsonValue>
where
    T: Serialize,
{
    let intermediate = serde_yaml::to_value(value)?;
    yaml_to_json(intermediate)
}

fn main() -> Result<()> {
    let path = env::args()
        .nth(1)
        .context("usage: pczt-json <transaction.pczt>")?;
    
    let output_path = env::args()
        .nth(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&path).with_extension("json"));

    let bytes = fs::read(&path)
        .with_context(|| format!("failed to read {path}"))?;

    if bytes.len() < 8 {
        bail!("PCZT data is shorter than the 8-byte header");
    }

    if &bytes[..4] != b"PCZT" {
        bail!("invalid PCZT magic bytes");
    }

    let version = u32::from_le_bytes(
        bytes[4..8]
            .try_into()
            .expect("the version slice is exactly four bytes"),
    );

    let payload = &bytes[8..];

    let json = match version {
        1 => {
            let pczt: pczt::Pczt =
                postcard::from_bytes(payload).map_err(|error| {
                    anyhow!("failed to decode PCZT v1: {error:?}")
                })?;

            serialize_as_json(pczt)?
        }

        _ => bail!("unsupported PCZT version: {version}"),
    };

    let file = File::create(&output_path)
        .with_context(|| {
            format!(
                "failed to create output file: {}",
                output_path.display()
            )
        })?;

    let mut writer = BufWriter::new(file);

    serde_json::to_writer_pretty(&mut writer, &json)
        .context("failed to serialize JSON")?;

    writer.write_all(b"\n")?;
    writer.flush()?;

    println!("JSON written to {}", output_path.display());

    Ok(())
}