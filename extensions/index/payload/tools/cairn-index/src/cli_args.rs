use crate::config::Config;
use crate::model::{SearchOptions, Tier};
use crate::util::AppResult;

pub(crate) fn take_flag(args: &mut Vec<String>, name: &str) -> bool {
    if let Some(index) = args.iter().position(|arg| arg == name) {
        args.remove(index);
        true
    } else {
        false
    }
}

pub(crate) fn take_value(args: &mut Vec<String>, name: &str) -> AppResult<Option<String>> {
    let Some(index) = args.iter().position(|arg| arg == name) else {
        return Ok(None);
    };
    args.remove(index);
    if index >= args.len() || args[index].starts_with("--") {
        return Err(format!("{name} requires a value").into());
    }
    Ok(Some(args.remove(index)))
}

pub(crate) fn take_values(args: &mut Vec<String>, name: &str) -> AppResult<Vec<String>> {
    let Some(index) = args.iter().position(|arg| arg == name) else {
        return Ok(Vec::new());
    };
    args.remove(index);
    let mut values = Vec::new();
    while index < args.len() && !args[index].starts_with("--") {
        values.push(args.remove(index));
    }
    if values.is_empty() {
        return Err(format!("{name} requires one or more values").into());
    }
    Ok(values)
}

pub(crate) fn take_positional(args: &mut Vec<String>, label: &str) -> AppResult<String> {
    let index = args
        .iter()
        .position(|arg| !arg.starts_with("--"))
        .ok_or_else(|| format!("missing {label}"))?;
    Ok(args.remove(index))
}

pub(crate) fn reject_args(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(format!("unrecognized arguments: {}", args.join(" ")).into())
    }
}

pub(crate) fn take_usize(args: &mut Vec<String>, name: &str, default: usize) -> AppResult<usize> {
    let value = take_value(args, name)?
        .map(|value| {
            value
                .parse::<usize>()
                .map_err(|_| format!("invalid {name}"))
        })
        .transpose()?
        .unwrap_or(default);
    if value == 0 {
        return Err(format!("{name} must be greater than zero").into());
    }
    Ok(value)
}

pub(crate) fn parse_search_options(
    args: &mut Vec<String>,
    config: &Config,
) -> AppResult<SearchOptions> {
    let scope = take_value(args, "--scope")?;
    if scope
        .as_deref()
        .is_some_and(|scope| scope != "knowledge" && scope != "code")
    {
        return Err("--scope must be knowledge or code".into());
    }
    let tiers = take_value(args, "--tier")?
        .map(|value| value.split(',').filter_map(Tier::parse).collect())
        .unwrap_or_default();
    let archive = take_flag(args, "--archive");
    let methodology = take_flag(args, "--methodology");
    let snippets = take_flag(args, "--snippets");
    let under = take_value(args, "--under")?;
    if under
        .as_deref()
        .is_some_and(|path| path.starts_with('/') || path.split('/').any(|part| part == ".."))
    {
        return Err("--under must be a contained repository-relative path".into());
    }
    let limit = take_value(args, "--limit")?
        .map(|value| {
            value
                .parse::<usize>()
                .map_err(|_| "invalid --limit".to_string())
        })
        .transpose()?
        .unwrap_or(config.default_limit);
    Ok(SearchOptions {
        limit,
        scope,
        tiers,
        archive,
        methodology,
        under,
        distinct_files: false,
        locations_per_file: 0,
        snippets,
    })
}
