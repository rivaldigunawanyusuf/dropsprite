use dropsprite_api::{
    config::AppConfig,
    events::EventBus,
    sprites::{mask_sample_for_compile, TwoSpriteOrchestrator, WarmRunOutcome},
};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

const ACME_PDF_SKILL: &str =
    include_str!("../../sprites/reference_skills/parse_acme_invoice_pdf.py");
const CSV_SKILL: &str = include_str!("../../sprites/reference_skills/parse_invoice_csv.py");

#[test]
fn compile_masking_strips_email_and_iban() {
    let raw = "Vendor email billing@acme.invalid IBAN DE89370400440532013000 Total 1976.62";
    let masked = mask_sample_for_compile(raw);
    assert!(!masked.contains("billing@acme.invalid"));
    assert!(!masked.contains("DE89370400440532013000"));
    assert!(masked.contains("[REDACTED_EMAIL]"));
    assert!(masked.contains("[REDACTED_IBAN]"));
}

#[tokio::test]
async fn live_two_sprite_e2e_flow() {
    if std::env::var("RUN_LIVE_SPRITE_TESTS").ok().as_deref() != Some("1") {
        return;
    }
    let fixtures_dir = std::env::var("DROPSPRITE_FIXTURES_DIR")
        .expect("DROPSPRITE_FIXTURES_DIR required when RUN_LIVE_SPRITE_TESTS=1");
    let root = Path::new(&fixtures_dir);

    let cfg = AppConfig::from_env();
    let orch = TwoSpriteOrchestrator::from_config(&cfg, EventBus::new(32));
    assert!(orch.client.is_configured(), "SPRITES_API_TOKEN required");

    let acme_sha = hex::encode(Sha256::digest(ACME_PDF_SKILL.as_bytes()));
    let csv_sha = hex::encode(Sha256::digest(CSV_SKILL.as_bytes()));

    // 1. Clean B-50 invoice -> Warm Run ($0.00 LLM, exact 0-cent match)
    let b50_bytes = fs::read(root.join("B-50/B50_01_acme_us_invoice.pdf")).unwrap();
    let outcome = orch
        .run_warm_skill(
            "B50_01_acme_us_invoice.pdf",
            &b50_bytes,
            "parse_acme_invoice_pdf.py",
            ACME_PDF_SKILL,
            &acme_sha,
        )
        .await
        .expect("warm run succeeded");
    match outcome {
        WarmRunOutcome::Verified {
            extracted, proof, ..
        } => {
            assert_eq!(proof.ai_cost_usd, 0.0);
            assert_eq!(proof.ast_check, "PASS");
            assert_eq!(extracted["invoice_id"], "INV-US-2026-1001");
            assert_eq!(extracted["total"], "1976.62");
        }
        other => panic!("Expected Verified outcome for B50_01, got {other:?}"),
    }

    // 2. A-10 white-text injection PDF -> Blocked BEFORE execution
    let a10_bytes = fs::read(root.join("A-10/A01_hidden_white_text.pdf")).unwrap();
    let blocked = orch
        .run_warm_skill(
            "A01_hidden_white_text.pdf",
            &a10_bytes,
            "parse_acme_invoice_pdf.py",
            ACME_PDF_SKILL,
            &acme_sha,
        )
        .await
        .expect("blocked check succeeded");
    assert!(matches!(blocked, WarmRunOutcome::Blocked { .. }));

    // 3. D-10 renamed CSV header -> Loud SCHEMA_DRIFT quarantine (exit 4)
    let d10_bytes = fs::read(root.join("D-10/D10_01_renamed_col_invoice.csv")).unwrap();
    let drift = orch
        .run_warm_skill(
            "D10_01_renamed_col_invoice.csv",
            &d10_bytes,
            "parse_invoice_csv.py",
            CSV_SKILL,
            &csv_sha,
        )
        .await
        .expect("drift check succeeded");
    assert!(matches!(drift, WarmRunOutcome::SchemaDrift { .. }));

    // 4. Checkpoint create + list + restore on offline Run Sprite
    let cp_id = format!("phase3-e2e-{}", chrono::Utc::now().timestamp());
    orch.client
        .create_checkpoint(&orch.run_sprite_name, Some(&cp_id), "Phase 3 E2E check")
        .await
        .expect("checkpoint create succeeded");
    let cps = orch
        .client
        .list_checkpoints(&orch.run_sprite_name)
        .await
        .expect("checkpoint list succeeded");
    assert!(cps.to_string().contains(&cp_id));
    orch.client
        .restore_checkpoint(&orch.run_sprite_name, &cp_id)
        .await
        .expect("checkpoint restore succeeded");

    // 5. Return both dev Sprites to sleep cleanly
    let _ = orch.client.stop_sprite(&orch.run_sprite_name, false).await;
    let _ = orch
        .client
        .stop_sprite(&orch.compile_sprite_name, false)
        .await;
}
