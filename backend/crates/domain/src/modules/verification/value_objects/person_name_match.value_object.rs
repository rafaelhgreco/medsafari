/// Compara o nome do perfil com o do registro, sem acentos, maiúsculas nem espaços repetidos.
pub struct PersonNameMatch;

impl PersonNameMatch {
    pub fn matches(a: &str, b: &str) -> bool {
        normalize(a) == normalize(b)
    }
}

fn normalize(raw: &str) -> String {
    let folded: String = raw.chars().flat_map(char::to_lowercase).map(fold).collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fold(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        other => other,
    }
}

#[cfg(test)]
#[path = "__tests__/person_name_match.value_object.test.rs"]
mod tests;
