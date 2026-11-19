use axum::http::{HeaderMap, header};

pub(crate) fn label(user_agent: Option<&str>) -> String {
    let Some(agent) = user_agent else {
        return UNKNOWN.to_string();
    };
    let browser = if agent.contains("Edg/") {
        "Edge"
    } else if agent.contains("OPR/") {
        "Opera"
    } else if agent.contains("Firefox/") {
        "Firefox"
    } else if agent.contains("Chrome/") || agent.contains("CriOS") {
        "Chrome"
    } else if agent.contains("Safari/") {
        "Safari"
    } else {
        return UNKNOWN.to_string();
    };
    // A ordem importa: iPhone e Android também citam "Mac OS X" e "Linux".
    let system = if agent.contains("Windows") {
        Some("Windows")
    } else if agent.contains("iPhone") || agent.contains("iPad") {
        Some("iOS")
    } else if agent.contains("Android") {
        Some("Android")
    } else if agent.contains("Macintosh") || agent.contains("Mac OS X") {
        Some("macOS")
    } else if agent.contains("Linux") || agent.contains("X11") {
        Some("Linux")
    } else {
        None
    };
    match system {
        Some(system) => format!("{browser} no {system}"),
        None => browser.to_string(),
    }
}

const UNKNOWN: &str = "Navegador desconhecido";

pub(crate) fn user_agent(headers: &HeaderMap) -> String {
    label(
        headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    )
}

#[cfg(test)]
#[path = "__tests__/user_agent_label.test.rs"]
mod tests;
