//! Rótulo legível do navegador, guardado na sessão ("Chrome no Windows").

pub fn label(user_agent: Option<&str>) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_23_br_23_label_names_browser_and_system() {
        let chrome_windows = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";
        let firefox_linux =
            "Mozilla/5.0 (X11; Linux x86_64; rv:132.0) Gecko/20100101 Firefox/132.0";
        let safari_iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";
        let edge_mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36 Edg/130.0";

        assert_eq!(label(Some(chrome_windows)), "Chrome no Windows");
        assert_eq!(label(Some(firefox_linux)), "Firefox no Linux");
        assert_eq!(label(Some(safari_iphone)), "Safari no iOS");
        assert_eq!(label(Some(edge_mac)), "Edge no macOS");
    }

    #[test]
    fn ac_23_br_23_label_falls_back_when_unknown() {
        assert_eq!(label(None), "Navegador desconhecido");
        assert_eq!(label(Some("curl/8.0")), "Navegador desconhecido");
    }
}
