use super::{GitChangedFile, GitRepoStatus};

/// Parses `git status --porcelain=v1 --branch -uall` output into a structured status.
pub fn parse_porcelain(raw: &str) -> GitRepoStatus {
    let mut status = GitRepoStatus {
        is_repo: true,
        ..GitRepoStatus::default()
    };

    for line in raw.lines() {
        if let Some(header) = line.strip_prefix("## ") {
            apply_branch_header(&mut status, header);
            continue;
        }
        if let Some(file) = parse_file_line(line) {
            status.changed.push(file);
        }
    }
    status
}

fn parse_file_line(line: &str) -> Option<GitChangedFile> {
    let code = line.get(..2)?.trim().to_string();
    let raw_path = line.get(3..)?;
    // Renames are reported as "old -> new"; only the new path matters for a commit.
    let path = raw_path.rsplit(" -> ").next().unwrap_or(raw_path);
    Some(GitChangedFile {
        path: path.trim_matches('"').to_string(),
        code,
    })
}

// Header shapes: "main...origin/main [ahead 1, behind 2]", "main", "No commits yet on main",
// "HEAD (no branch)".
fn apply_branch_header(status: &mut GitRepoStatus, header: &str) {
    let (names, tracking) = match header.split_once(" [") {
        Some((names, tracking)) => (names, Some(tracking.trim_end_matches(']'))),
        None => (header, None),
    };

    if let Some(branch) = names.strip_prefix("No commits yet on ") {
        status.branch = Some(branch.to_string());
        return;
    }
    if names.starts_with("HEAD (no branch)") {
        return;
    }

    match names.split_once("...") {
        Some((branch, upstream)) => {
            status.branch = Some(branch.to_string());
            status.upstream = Some(upstream.to_string());
        }
        None => status.branch = Some(names.to_string()),
    }

    let Some(tracking) = tracking else {
        return;
    };
    for part in tracking.split(", ") {
        if let Some(count) = part.strip_prefix("ahead ") {
            status.ahead = count.parse().unwrap_or(0);
        } else if let Some(count) = part.strip_prefix("behind ") {
            status.behind = count.parse().unwrap_or(0);
        }
    }
}
