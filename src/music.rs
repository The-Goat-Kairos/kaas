use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;
use std::{fs::File, path::Path};

use crossterm::cursor::MoveTo;
use crossterm::terminal::{Clear, ClearType, window_size};
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode},
};

use anyhow::{Context, Result, bail};
use lofty::{
    file::{AudioFile, TaggedFileExt},
    probe::Probe,
    tag::Accessor,
};
use rand::seq::SliceRandom;
use rodio::{Decoder, Player};

use crate::context::AppContext;

pub fn run(_context: &AppContext, repeat: bool, file: Option<PathBuf>) -> Result<()> {
    let requested = file.unwrap_or_else(|| PathBuf::from("."));

    let (fixed_file, folder) = if requested.is_file() {
        (Some(requested), None)
    } else if requested.is_dir() {
        (None, Some(requested))
    } else {
        bail!("Not a file or directory: {}", requested.display());
    };

    let mut stream =
        rodio::DeviceSinkBuilder::open_default_sink().expect("Couldn't open default audio stream");
    stream.log_on_drop(false);

    let player = Player::connect_new(stream.mixer());
    let mut current_track: Option<PathBuf> = None;

    play_next(
        &player,
        fixed_file.as_deref(),
        folder.as_deref(),
        &mut current_track,
    )?;

    println!("Press q to quit, Space to pause/resume, Ctrl+C to quit.");

    enable_raw_mode().context("Enabling terminal raw mode")?;
    let result = playback_loop(
        &player,
        repeat,
        fixed_file.as_deref(),
        folder.as_deref(),
        &mut current_track,
    );
    let terminal_result = disable_raw_mode().context("Disabling terminal raw mode");

    result?;
    terminal_result?;
    Ok(())
}

fn playback_loop(
    player: &Player,
    repeat: bool,
    fixed_file: Option<&Path>,
    folder: Option<&Path>,
    current_track: &mut Option<PathBuf>,
) -> Result<()> {
    let mut paused = false;

    loop {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => {
                        if !repeat {
                            break;
                        }
                        player.clear();
                        play_next(player, fixed_file, folder, current_track)?;
                        continue;
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Char(' ') => {
                        if paused {
                            player.play()
                        } else {
                            player.pause()
                        }
                        paused = !paused;
                    }
                    _ => {}
                }
            }
        }

        if !paused && player.empty() {
            if !repeat {
                break;
            }
            play_next(player, fixed_file, folder, current_track)?;
        }
    }
    Ok(())
}

fn play_next(
    player: &Player,
    fixed_file: Option<&Path>,
    folder: Option<&Path>,
    current_track: &mut Option<PathBuf>,
) -> Result<()> {
    let path = match fixed_file {
        Some(path) => path.to_path_buf(),
        None => choose_random_audio_file(folder.context("No file or folder was provided.")?)?,
    };
    print_metadata(&path)?;

    let source = Decoder::try_from(File::open(&path)?)
        .with_context(|| format!("Could not decode {}", path.display()))?;

    player.append(source);
    player.play();
    *current_track = Some(path);

    Ok(())
}

fn choose_random_audio_file(folder: &Path) -> Result<PathBuf> {
    let mut files = std::fs::read_dir(folder)
        .with_context(|| format!("Could not read directory {}", folder.display()))?
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac"
                        )
                    })
        })
        .collect::<Vec<_>>();

    files.shuffle(&mut rand::rng());

    files
        .into_iter()
        .next()
        .with_context(|| format!("No supported audio files found in {}", folder.display()))
}

fn print_metadata(path: &Path) -> Result<()> {
    let tagged_file = Probe::open(path)
        .with_context(|| format!("Could not inspect {}", path.display()))?
        .read()
        .with_context(|| format!("Could not read metadata from {}", path.display()))?;

    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());

    let mut out = std::io::stdout().lock();

    crossterm::execute!(out, Clear(ClearType::All), MoveTo(0, 0))?;

    let playing = format!("Playing: {}", path.display());
    let cols = window_size().unwrap().columns;
    let line = "=".repeat((playing.len() + 2).min(cols as usize));

    // Helper so we always do proper \r\n
    macro_rules! w {
        ($($arg:tt)*) => {
            write!(out, $($arg)*)?;
            write!(out, "\r\n")?;
        };
    }

    w!("{}", line);
    w!(" {} ", playing);
    w!("{}", line);
    w!("");

    if let Some(tag) = tag {
        w!("Title:   {}", tag.title().as_deref().unwrap_or("Unknown"));
        w!("Artist:  {}", tag.artist().as_deref().unwrap_or("Unknown"));
        w!("Album:   {}", tag.album().as_deref().unwrap_or("Unknown"));
        w!("Genre:   {}", tag.genre().as_deref().unwrap_or("Unknown"));
        w!("Comment: {}", tag.comment().as_deref().unwrap_or("Unknown"));
        w!(
            "Track:   {}",
            tag.track().map_or_else(|| "Unknown".into(), |n| n.to_string())
        );
        w!(
            "Disk:    {}",
            tag.disk().map_or_else(|| "Unknown".into(), |n| n.to_string())
        );
        w!("Date:    {:?}", tag.date());
    } else {
        w!("No metadata tags found.");
    }

    w!("");
    w!("Length:  {:?}", tagged_file.properties().duration());
    w!("");
    w!("Controls: [Space] Pause/Resume   [q] Next   [Ctrl+C] Quit");

    out.flush()?;
    Ok(())
}
