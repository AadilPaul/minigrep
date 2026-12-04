pub fn search<'a>(
    query: &str,
    contents: &'a str,
    ignore_case: bool,
    match_whole: bool,
) -> Vec<&'a str> {
    let mut results = Vec::new();
    if ignore_case && !match_whole {
        let query = query.to_lowercase();
        for line in contents.lines() {
            if line.to_lowercase().contains(&query) {
                results.push(line.trim());
            }
        }
    } else if match_whole && !ignore_case {
        for line in contents.lines() {
            for word in line.split_whitespace() {
                if word == query {
                    results.push(line.trim());
                }
            }
        }
    } else if match_whole && ignore_case {
        let query = query.to_lowercase();
        for line in contents.lines() {
            for word in line.split_whitespace() {
                if word.to_lowercase() == query {
                    results.push(line.trim());
                }
            }
        }
    } else if !match_whole && !ignore_case {
        for line in contents.lines() {
            if line.contains(query) {
                results.push(line.trim());
            }
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
        Rust:
        safe, fast, productive.
        Pick three.
        Duct tape";
        // let res:  Vec::new();
        assert_ne!(vec!["Duct tape"], search(query, contents, false, false));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
        Rust:
        safe, fast, productive,
        Trust me.";
        // dbg!(search(query, contents, true, false));
        assert_eq!(
            vec!["Rust:", "Trust me."],
            search(query, contents, true, false)
        );
    }

    #[test]
    fn match_whole() {
        let query = "afe";
        let contents = "\
        Rust:
        safe, fast, productive,
        Trust me.";

        assert_ne!(
            vec!["safe, fast, productive,"],
            search(query, contents, false, true)
        );
    }
}
