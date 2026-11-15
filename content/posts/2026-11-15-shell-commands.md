+++
name = "(Un)Common Shell Commands"
blurb = "Unique commands used in personal, common workflows"
date = "2026-11-15"
article= "uncommon-shell-commands"
tags = ["dev"]
+++

> [!NOTE]  
> **This article is a <u>WIP</u>**.

My shell does not feel like home without `tmux`, `fish`, `bat`, `eza`, `helix`,
and `jujutsu`. In addition to my common [`/tools`](/tools) and other standard
utils, these workflows utilize the following commands: `rad`, `jq`, `delta`,
`tealdeer` `tmuxp`...

> [!NOTE]  
> In addition to the tools listed here, if you're looking for cool utils, check
> out my full
> [mise config](https://github.com/HarrisonHall/dotfiles/blob/main/pkgs/mise/config.toml).

## Generating PR Descriptions: `jj pr-log`

Making a PR? What changed? This only takes you as far as you detail your
commits.

```toml
[aliases]
pr-log = ["log", "--reversed", "-r", "trunk()..@", "-T", "pr", "-G"]

[template-aliases]
"commit_pr(commit)" = """
if(commit.description().trim().len() > 0,
  concat(
    "- ",
    commit.description().first_line(),
    "\n",
    commit.description().lines().map(|line|
      if(
        line != commit.description().first_line() && line.trim().len() > 0,
        if(
          line.starts_with("-"),
          concat(
            "  ",
            line,
            "\n",
          ),
          if(
            line.starts_with(" "),
            concat(
              "  ",
              line,
              "\n",
            ),
            concat(
              "  - ",
              line.trim(),
              "\n",
            ),
          )
        ),
        ""
      )
    ).join(""),
  )
)
"""
pr = "commit_pr(self)"
pr_with_rev = """
concat(
  format_root_commit(self),
  commit_pr(self),
)
"""
```

## Getting Files for a Patch

TODO: Get copy file command

| Action                  | Command                                         |
| ----------------------- | ----------------------------------------------- |
| List files              | `jj diff -r "trunk()..@" --name-only`           |
| Copy files to directory | `jj diff -r "trunk()..@" --name-only  \| xargs` |
