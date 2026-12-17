use anyhow::{Context, Result};
use std::time::Duration;
use tracing::info;
use xxer::site::{common::Site, instagram::ViewType};

use crate::args::{Cli, InstagramBookmarksArgs};
use xxer::{downloader::instagram::DownloaderOptions, site::instagram::Instagram};

pub async fn bookmarks(
    instagram_bookmarks_args: &InstagramBookmarksArgs,
    args: &Cli,
) -> Result<()> {
    if let Some(cookie_file) = &args.cookie {
        if instagram_bookmarks_args.list_collections {
            info!("List Collections (--lc) flag is passed");
            if let Some(collections) = Instagram::new(cookie_file).get_collections().await? {
                for c in collections {
                    println!("{c}");
                }
            }

            return Ok(());
        }

        let collection_ids = instagram_bookmarks_args.collection_id.clone();

        let slides = if instagram_bookmarks_args.all {
            eprintln!("Gathering all your bookmarks. This may take some time!");

            Instagram::new(cookie_file)
                .get(ViewType::Bookmarks { collection_ids }, None)
                .await
                .context("failed to get the ViewType")?
        } else {
            Instagram::new(cookie_file)
                .get(
                    ViewType::Bookmarks { collection_ids },
                    Some(instagram_bookmarks_args.limit),
                )
                .await
                .context("failed to get the ViewType")?
        };

        DownloaderOptions::new()
            .timeout(Duration::from_millis(instagram_bookmarks_args.timeout))
            .download(slides, Some(instagram_bookmarks_args.thread_count))
            .await;
    } else {
        anyhow::bail!("Site requires a cookie file. see --help");
    }

    Ok(())
}
