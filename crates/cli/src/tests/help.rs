//! What `--help` says and how a command is typed, read from the command line's own definition:
//! `--yes` and `-y` agree to send wherever `--allow-send` does, every argument and option says
//! what it is, and a nested command's usage line names the project its parent takes.

use clap::{ArgMatches, CommandFactory, Parser};

use crate::Cli;

/// The matches of the command `words` reach, the deepest subcommand's.
fn leaf(words: &[&str]) -> ArgMatches {
    let mut matches = Cli::command()
        .try_get_matches_from(std::iter::once("kalamu-cli").chain(words.iter().copied()))
        .unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    while let Some((_, sub)) = matches.remove_subcommand() {
        matches = sub;
    }
    matches
}

#[test]
fn yes_agrees_to_send_wherever_allow_send_does() {
    for line in [
        "projects meaning letters prepare",
        "projects meaning letters ask salt trade",
        "projects themes letters synthesise trade --model m",
        "projects themes letters next-interview --model m",
        "projects dictionary letters propose --model m",
    ] {
        let words: Vec<&str> = line.split(' ').collect();
        assert!(!leaf(&words).get_flag("allow_send"), "{words:?}");
        for flag in ["--allow-send", "--yes", "-y"] {
            let typed: Vec<&str> = words.iter().copied().chain([flag]).collect();
            assert!(leaf(&typed).get_flag("allow_send"), "{typed:?}");
            // The whole command line reads it too, not only its matches.
            assert!(
                Cli::try_parse_from(std::iter::once("kalamu-cli").chain(typed.iter().copied()))
                    .is_ok(),
                "{typed:?}"
            );
        }
    }
}

/// Every command, its subcommands' included, with the names that reach it.
fn every(command: &clap::Command, path: Vec<String>, all: &mut Vec<(Vec<String>, clap::Command)>) {
    all.push((path.clone(), command.clone()));
    for sub in command.get_subcommands() {
        let mut next = path.clone();
        next.push(sub.get_name().to_string());
        every(sub, next, all);
    }
}

#[test]
fn every_command_argument_and_option_says_what_it_is() {
    let mut cli = Cli::command();
    cli.build();
    let mut all = Vec::new();
    every(&cli, Vec::new(), &mut all);
    let mut silent = Vec::new();
    for (path, command) in &all {
        if path.last().is_some_and(|n| n != "help") && command.get_about().is_none() {
            silent.push(format!("{}: no about line", path.join(" ")));
        }
        for arg in command.get_arguments() {
            if arg.get_help().is_none() && !arg.is_hide_set() {
                silent.push(format!("{}: {}", path.join(" "), arg.get_id()));
            }
        }
    }
    assert!(silent.is_empty(), "with no help text: {silent:#?}");
}

#[test]
fn the_proposals_commands_usage_names_the_project() {
    let mut cli = Cli::command();
    cli.build();
    let proposals = cli
        .find_subcommand_mut("projects")
        .and_then(|c| c.find_subcommand_mut("dictionary"))
        .and_then(|c| c.find_subcommand_mut("proposals"))
        .expect("projects dictionary proposals");
    for name in ["accept", "dismiss", "forget"] {
        let command = proposals
            .find_subcommand_mut(name)
            .expect("a proposals command");
        let usage = command.render_usage().to_string();
        assert!(
            usage.contains(&format!("projects dictionary <PROJECT> proposals {name} ")),
            "{usage}"
        );
        // The line is written by hand: it still names everything the command must be given.
        for arg in command.get_arguments() {
            let named = arg
                .get_value_names()
                .and_then(|v| v.first())
                .map(|v| format!("<{v}>"));
            if arg.is_positional() || arg.is_required_set() {
                let named = named.expect("a value name");
                assert!(usage.contains(&named), "{usage} lacks {named}");
            }
        }
    }
}
