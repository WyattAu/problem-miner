//! `problem-miner` CLI: `run` (mine + emit digests), `handoff`
//! (outreachkit-ready draft for an accepted finding), `lint` (template
//! check over intel/ digests).

use clap::{Parser, Subcommand};
use problem_miner_core::digest;
use problem_miner_core::handoff;
use problem_miner_core::run::{self, RunOpts};
use problem_miner_core::state;
use std::path::PathBuf;

/// Scheduled miner turning public signals of company pain into
/// need-radar-compatible digests. v1 is deterministic only — no LLM
/// extraction, quote-or-reject on every digest.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Fetch configured sources, grade findings, write the top-N
    /// digests into intel/. A run that finds nothing is a no-op.
    Run {
        /// Max digests written this run (REQ-8; operator decision
        /// 2026-12-24: default 40, daily cadence).
        #[arg(long, default_value_t = 40)]
        cap: usize,
        /// Print the planned top-N from the findings index without
        /// fetching or writing (REQ-8 oracle).
        #[arg(long)]
        dry_run: bool,
        /// Run every source regardless of cadence.
        #[arg(long)]
        all_sources: bool,
        /// Max pages fetched per source this run.
        #[arg(long, default_value_t = 2)]
        page_budget: u32,
        /// Config directory.
        #[arg(long, default_value = "config")]
        config_dir: PathBuf,
        /// State directory (estate.data v1 envelopes).
        #[arg(long, default_value = "state")]
        state_dir: PathBuf,
        /// Digest output directory (the need-radar glob target).
        #[arg(long, default_value = "intel")]
        intel_dir: PathBuf,
    },
    /// Emit an outreachkit-ready draft for an operator-accepted
    /// finding. Drafts only — nothing is sent, ever (REQ-10).
    Handoff {
        /// Finding id (from the findings index).
        #[arg(long)]
        finding: String,
        /// State directory holding the findings index.
        #[arg(long, default_value = "state")]
        state_dir: PathBuf,
        /// Draft output directory.
        #[arg(long, default_value = "handoff")]
        out_dir: PathBuf,
    },
    /// Lint intel/ digests against the REQ-4 template (fields present,
    /// quote present, ≤3000-char body, one problem per file).
    Lint {
        /// Digest directory to check.
        #[arg(long, default_value = "intel")]
        intel_dir: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Run {
            cap,
            dry_run,
            all_sources,
            page_budget,
            config_dir,
            state_dir,
            intel_dir,
        } => {
            let opts = RunOpts {
                cap,
                dry_run,
                all_sources,
                page_budget,
                config_dir,
                state_dir,
                intel_dir,
            };
            let rt = tokio::runtime::Runtime::new()?;
            let report = rt.block_on(run::run(&opts))?;
            for line in &report.lines {
                println!("{line}");
            }
            if report.digests.is_empty() {
                println!(
                    "no digests written this run ({} findings, {} skips) — no-op success",
                    report.findings_new, report.skips
                );
            }
        }
        Command::Handoff {
            finding,
            state_dir,
            out_dir,
        } => {
            let index = state::load_index(&state_dir.join("problemminer.findings-index.v1.json"))?
                .unwrap_or_default();
            let stored = index
                .findings
                .get(&finding)
                .ok_or_else(|| anyhow::anyhow!("finding {finding} not in index"))?
                .clone();
            let draft = handoff::draft_for(&stored, &index)?;
            std::fs::create_dir_all(&out_dir)?;
            std::fs::write(out_dir.join(&draft.filename), &draft.content)?;
            println!("draft: {}", out_dir.join(&draft.filename).display());
            for lead in &draft.leads {
                println!("  gated: {}", lead.email);
            }
            for (email, reason) in &draft.rejected {
                println!("  rejected: {email} — {reason}");
            }
        }
        Command::Lint { intel_dir } => {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&intel_dir)?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "md").unwrap_or(false))
                .collect();
            files.sort();
            if files.is_empty() {
                println!("no digests in {}", intel_dir.display());
                return Ok(());
            }
            let mut bad = 0;
            for path in files {
                let text = std::fs::read_to_string(&path)?;
                match digest::lint(&text) {
                    Ok(()) => println!("ok: {}", path.display()),
                    Err(e) => {
                        bad += 1;
                        println!("FAIL: {} — {e}", path.display());
                    }
                }
            }
            if bad > 0 {
                anyhow::bail!("{bad} digest(s) failed the template lint");
            }
        }
    }
    Ok(())
}
