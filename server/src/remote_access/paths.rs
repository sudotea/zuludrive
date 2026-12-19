pub const ROOT_PATH: &str = "/";

pub fn segments(path: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                result.pop();
            }
            name => result.push(name.to_string()),
        }
    }
    result
}

pub fn display(segments: &[String]) -> String {
    if segments.is_empty() {
        ROOT_PATH.to_string()
    } else {
        format!("/{}", segments.join("/"))
    }
}

pub fn split_last(segments: &[String]) -> Option<(&[String], &str)> {
    let (last, parent) = segments.split_last()?;
    Some((parent, last.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_normalized() {
        assert_eq!(segments("/a/./b//c/../d"), vec!["a", "b", "d"]);
        assert_eq!(segments("../../.."), Vec::<String>::new());
        assert_eq!(display(&segments(".")), "/");
        assert_eq!(display(&segments("docs/notes.txt")), "/docs/notes.txt");
    }

    #[test]
    fn last_segment_is_split_off() {
        let parts = segments("/a/b/c.txt");
        let (parent, name) = split_last(&parts).unwrap();
        assert_eq!(parent, ["a", "b"]);
        assert_eq!(name, "c.txt");
        assert!(split_last(&[]).is_none());
    }
}
