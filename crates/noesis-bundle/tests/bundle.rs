#![forbid(unsafe_code)]

use noesis_bundle::*;
use noesis_core::{NoesisEngine, RawNoteInput, VaultConfig};
use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

fn sample_vault() -> (noesis_core::VaultBuildOutput, BTreeMap<String, String>) {
    let inputs = vec![
        RawNoteInput {
            vault_path: "courses/CS1003-systems/lesson-1.md".into(),
            markdown: "---\ntitle: Systems 1\ndraft: false\n---\nMerhaba [[lesson-2]].".into(),
        },
        RawNoteInput {
            vault_path: "courses/CS1003-systems/lesson-2.md".into(),
            markdown: "---\ntitle: Systems 2\n---\nİkinci not.".into(),
        },
        RawNoteInput {
            vault_path: "courses/CS1003-systems/gizli.md".into(),
            markdown: "---\ntitle: Gizli\ndraft: true\n---\nSızmamalı.".into(),
        },
    ];
    let mut raw_map = BTreeMap::new();
    for inp in &inputs {
        raw_map.insert(inp.vault_path.clone(), inp.markdown.clone());
    }
    let vault = NoesisEngine::build_vault(inputs, vec![], &VaultConfig::default());
    (vault, raw_map)
}

fn make_keys() -> (SigningKeyPair, TrustStore) {
    let kp = SigningKeyPair::from_seed_bytes("key-2026", [42u8; 32]);
    let mut store = TrustStore::new();
    store.add_record(&kp.public_record()).unwrap();
    (kp, store)
}

#[test]
fn roundtrip_determinism_draft_exclusion_and_delta() {
    let (vault, raw_map) = sample_vault();
    let (kp, store) = make_keys();
    let media = vec![BundleMediaInput::from_bytes(
        "ekler/şema.png",
        vec![1, 2, 3, 4],
    )];
    let input = BundleWriteInput {
        bundle_id: "demo-atlas".into(),
        version_code: 10,
        created_utc: "2026-12-29T15:00:00Z".into(),
        vault: &vault,
        raw_markdown_by_path: &raw_map,
        media: &media,
        quizzes: &[],
        external_media: &[],
        signing_key: &kp,
    };

    let b1 = write_bundle_bytes(&input).unwrap();
    let b2 = write_bundle_bytes(&input).unwrap();
    assert_eq!(b1, b2);

    let verified = verify_bundle_bytes(&b1, &store, &BundleLimits::default(), Some(9)).unwrap();
    assert_eq!(verified.manifest.note_count, 2);
    assert_eq!(verified.manifest.media_count, 1);
    assert!(verified.manifest.external_media.is_empty());
    assert_eq!(
        verified.manifest.course_index.get("CS 1003").map(Vec::len),
        Some(2)
    );
    let idx = verified.read_index().unwrap();
    assert_eq!(idx.notes.len(), 2);
    assert!(idx.notes.iter().all(|n| n.title != "Gizli"));
    let first_id = &idx.notes[0].note_id;
    let md = verified.read_note_markdown(first_id).unwrap();
    assert!(!md.contains("Sızmamalı"));
    assert_eq!(
        verified.read_media("media/ekler/şema.png"),
        Some(&[1, 2, 3, 4][..])
    );

    let mut local = BTreeMap::new();
    local.insert(idx.notes[0].note_id.clone(), idx.notes[0].md_sha256.clone());
    local.insert("n-removed".into(), "deadbeef".into());
    let delta = verified.compute_delta(&local).unwrap();
    assert_eq!(delta.unchanged_note_ids, vec![idx.notes[0].note_id.clone()]);
    assert_eq!(delta.added_note_ids, vec![idx.notes[1].note_id.clone()]);
    assert_eq!(delta.removed_note_ids, vec!["n-removed".to_owned()]);
    assert!(delta.changed_note_ids.is_empty());

    let tmp_dir =
        std::env::temp_dir().join(format!("noesis-bundle-roundtrip-{}", std::process::id()));
    let out_file = tmp_dir.join("atlas.noesis");
    let mf = write_bundle_atomic(&out_file, &input, &store, &BundleLimits::default()).unwrap();
    assert_eq!(mf.version_code, 10);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn streaming_file_media_external_media_and_selective_reader() {
    let (vault, raw_map) = sample_vault();
    let (kp, store) = make_keys();
    let tmp_dir = std::env::temp_dir().join(format!("noesis-bundle-stream-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).unwrap();

    let payload: Vec<u8> = (0u32..100_000).map(|i| (i % 251) as u8).collect();
    let expected_hash = sha256_hex(&payload);
    let (stream_hash, stream_size) = sha256_reader(Cursor::new(&payload)).unwrap();
    assert_eq!(stream_hash, expected_hash);
    assert_eq!(stream_size, payload.len() as u64);

    let bin_path = tmp_dir.join("diagram.webp");
    std::fs::write(&bin_path, &payload).unwrap();
    let txt_path = tmp_dir.join("notes.txt");
    let txt_bytes = b"streaming text payload".repeat(200);
    std::fs::write(&txt_path, &txt_bytes).unwrap();

    let media = vec![
        BundleMediaInput::from_file("ekler/şema.webp", &bin_path),
        BundleMediaInput::from_file("ekler/veri.txt", &txt_path),
    ];
    let external = vec![
        ExternalMediaEntry {
            path: "video/z-ders.mp4".into(),
            sha256: "bbbb".into(),
            size_bytes: 2048,
            mime: "video/mp4".into(),
        },
        ExternalMediaEntry {
            path: "video/a-ders.mp4".into(),
            sha256: "aaaa".into(),
            size_bytes: 1024,
            mime: "video/mp4".into(),
        },
    ];
    let input = BundleWriteInput {
        bundle_id: "demo-stream".into(),
        version_code: 42,
        created_utc: "2026-12-29T16:00:00Z".into(),
        vault: &vault,
        raw_markdown_by_path: &raw_map,
        media: &media,
        quizzes: &[],
        external_media: &external,
        signing_key: &kp,
    };

    let mut buf1 = Cursor::new(Vec::new());
    let mut buf2 = Cursor::new(Vec::new());
    write_bundle_to_writer(&mut buf1, &input).unwrap();
    write_bundle_to_writer(&mut buf2, &input).unwrap();
    assert_eq!(buf1.into_inner(), buf2.into_inner());

    let out_file = tmp_dir.join("stream.noesis");
    let limits = BundleLimits::default();
    let mf = write_bundle_atomic(&out_file, &input, &store, &limits).unwrap();
    assert_eq!(mf.version_code, 42);
    assert_eq!(mf.media_count, 2);
    assert_eq!(mf.external_media.len(), 2);
    assert_eq!(mf.external_media[0].path, "video/a-ders.mp4");
    assert_eq!(mf.external_media[1].path, "video/z-ders.mp4");

    let mut streamed = verify_bundle_streaming_file(&out_file, &store, &limits, Some(41)).unwrap();
    assert_eq!(streamed.manifest, mf);
    let idx = streamed.read_index().unwrap();
    assert_eq!(idx.notes.len(), 2);
    let first_id = idx.notes[0].note_id.clone();
    let md = streamed.read_note_markdown(&first_id).unwrap();
    assert!(!md.contains("Sızmamalı"));

    let mut extracted_webp = Vec::new();
    let copied_webp = streamed
        .copy_entry_to_writer("media/ekler/şema.webp", &mut extracted_webp)
        .unwrap();
    assert_eq!(copied_webp, payload.len() as u64);
    assert_eq!(extracted_webp, payload);

    let mut extracted_txt = Vec::new();
    let copied_txt = streamed
        .copy_entry_to_writer("media/ekler/veri.txt", &mut extracted_txt)
        .unwrap();
    assert_eq!(copied_txt, txt_bytes.len() as u64);
    assert_eq!(extracted_txt, txt_bytes);

    let mut dummy = Vec::new();
    assert_eq!(
        streamed
            .copy_entry_to_writer("../evil.md", &mut dummy)
            .unwrap_err()
            .code,
        BundleErrorCode::PathTraversal
    );
    assert_eq!(
        streamed
            .copy_entry_to_writer("manifest.json", &mut dummy)
            .unwrap_err()
            .code,
        BundleErrorCode::MissingEntry
    );

    let mut local = BTreeMap::new();
    local.insert(idx.notes[0].note_id.clone(), idx.notes[0].md_sha256.clone());
    local.insert("n-removed".into(), "deadbeef".into());
    let delta = streamed.compute_delta(&local).unwrap();
    assert_eq!(delta.unchanged_note_ids, vec![idx.notes[0].note_id.clone()]);
    assert_eq!(delta.added_note_ids, vec![idx.notes[1].note_id.clone()]);
    assert_eq!(delta.removed_note_ids, vec!["n-removed".to_owned()]);
    assert!(delta.changed_note_ids.is_empty());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

fn repack_zip(bytes: &[u8], mutate: impl FnOnce(&mut Vec<(String, Vec<u8>, u32)>)) -> Vec<u8> {
    let mut reader = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut items = Vec::new();
    for i in 0..reader.len() {
        let mut f = reader.by_index(i).unwrap();
        let name = f.name().to_owned();
        let mode = f.unix_mode().unwrap_or(0o644);
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut data).unwrap();
        items.push((name, data, mode));
    }
    mutate(&mut items);
    let mut out = Cursor::new(Vec::new());
    {
        let mut w = ZipWriter::new(&mut out);
        for (name, data, mode) in items {
            let opts = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .unix_permissions(mode);
            if (mode & 0o170000) == 0o120000 {
                let target = String::from_utf8_lossy(&data);
                w.add_symlink(name, target, opts).unwrap();
            } else {
                w.start_file(name, opts).unwrap();
                w.write_all(&data).unwrap();
            }
        }
        w.finish().unwrap();
    }
    out.into_inner()
}

#[test]
fn streaming_verifier_rejects_security_vectors() {
    let (vault, raw_map) = sample_vault();
    let (kp, store) = make_keys();
    let tmp_dir =
        std::env::temp_dir().join(format!("noesis-bundle-stream-sec-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let limits = BundleLimits::default();

    let input = BundleWriteInput {
        bundle_id: "sec-stream".into(),
        version_code: 7,
        created_utc: "2026-12-29T15:00:00Z".into(),
        vault: &vault,
        raw_markdown_by_path: &raw_map,
        media: &[],
        quizzes: &[],
        external_media: &[],
        signing_key: &kp,
    };
    let good_path = tmp_dir.join("good.noesis");
    write_bundle_atomic(&good_path, &input, &store, &limits).unwrap();
    let good_bytes = std::fs::read(&good_path).unwrap();

    let err = verify_bundle_streaming_file(&good_path, &store, &limits, Some(7))
        .err()
        .unwrap();
    assert_eq!(err.code, BundleErrorCode::DowngradeRejected);

    let tampered_note = repack_zip(&good_bytes, |items| {
        for (name, data, _) in items.iter_mut() {
            if name.starts_with("notes/") {
                data[0] ^= 0xff;
                break;
            }
        }
    });
    let tampered_path = tmp_dir.join("tampered.noesis");
    std::fs::write(&tampered_path, &tampered_note).unwrap();
    let err = verify_bundle_streaming_file(&tampered_path, &store, &limits, None)
        .err()
        .unwrap();
    assert_eq!(err.code, BundleErrorCode::HashMismatch);

    let bomb_media = vec![BundleMediaInput::from_bytes(
        "bomb.bin",
        vec![0u8; 2 * 1024 * 1024],
    )];
    let bomb_input = BundleWriteInput {
        bundle_id: "bomb-stream".into(),
        version_code: 1,
        created_utc: "2026-12-29T15:00:00Z".into(),
        vault: &vault,
        raw_markdown_by_path: &raw_map,
        media: &bomb_media,
        quizzes: &[],
        external_media: &[],
        signing_key: &kp,
    };
    let bomb_bytes = write_bundle_bytes(&bomb_input).unwrap();
    let bomb_path = tmp_dir.join("bomb.noesis");
    std::fs::write(&bomb_path, &bomb_bytes).unwrap();
    let err = verify_bundle_streaming_file(&bomb_path, &store, &limits, None)
        .err()
        .unwrap();
    assert_eq!(err.code, BundleErrorCode::ZipBombDetected);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn rejects_all_security_attack_vectors() {
    let (vault, raw_map) = sample_vault();
    let (kp, store) = make_keys();
    let input = BundleWriteInput {
        bundle_id: "sec".into(),
        version_code: 5,
        created_utc: "2026-12-29T15:00:00Z".into(),
        vault: &vault,
        raw_markdown_by_path: &raw_map,
        media: &[],
        quizzes: &[],
        external_media: &[],
        signing_key: &kp,
    };
    let good = write_bundle_bytes(&input).unwrap();
    let limits = BundleLimits::default();

    let err = verify_bundle_bytes(&good, &store, &limits, Some(5)).unwrap_err();
    assert_eq!(err.code, BundleErrorCode::DowngradeRejected);

    let err = verify_bundle_bytes(&good, &TrustStore::new(), &limits, None).unwrap_err();
    assert_eq!(err.code, BundleErrorCode::UntrustedKey);

    let priv_err = PublicKeyRecord::from_json_str(
        r#"{"key_id":"k","public_key_base64":"AAAA","seed_b64":"secret"}"#,
    )
    .unwrap_err();
    assert_eq!(priv_err.code, BundleErrorCode::PrivateKeyRejected);

    let traversal = repack_zip(&good, |items| {
        items.push(("../evil.md".into(), b"x".to_vec(), 0o644));
    });
    assert_eq!(
        verify_bundle_bytes(&traversal, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::PathTraversal
    );

    let symlink = repack_zip(&good, |items| {
        items.push(("notes/link.md".into(), b"/etc/passwd".to_vec(), 0o120777));
    });
    assert_eq!(
        verify_bundle_bytes(&symlink, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::SymlinkRejected
    );

    let dup = repack_zip(&good, |items| {
        let mut mf_bytes = Vec::new();
        for (name, data, _) in items.iter_mut() {
            if name == "manifest.json" {
                let mut mf: BundleManifest = serde_json::from_slice(data).unwrap();
                let first = mf.files[0].clone();
                mf.files.push(first);
                mf_bytes = serde_json::to_vec(&mf).unwrap();
                *data = mf_bytes.clone();
            }
        }
        let sig = kp.sign_bytes(&mf_bytes).to_vec();
        for (name, data, _) in items.iter_mut() {
            if name == "manifest.sig" {
                *data = sig.clone();
            }
        }
    });
    assert_eq!(
        verify_bundle_bytes(&dup, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::DuplicateEntry
    );

    let unlisted = repack_zip(&good, |items| {
        items.push(("extra.txt".into(), b"unlisted".to_vec(), 0o644));
    });
    assert_eq!(
        verify_bundle_bytes(&unlisted, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::UnlistedEntry
    );

    let missing = repack_zip(&good, |items| {
        items.retain(|(name, _, _)| name != "index.json");
    });
    assert_eq!(
        verify_bundle_bytes(&missing, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::MissingEntry
    );

    let tampered_manifest = repack_zip(&good, |items| {
        for (name, data, _) in items.iter_mut() {
            if name == "manifest.json" {
                data.push(b' ');
            }
        }
    });
    assert_eq!(
        verify_bundle_bytes(&tampered_manifest, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::InvalidSignature
    );

    let tampered_note = repack_zip(&good, |items| {
        for (name, data, _) in items.iter_mut() {
            if name.starts_with("notes/") {
                data[0] ^= 0xff;
                break;
            }
        }
    });
    assert_eq!(
        verify_bundle_bytes(&tampered_note, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::HashMismatch
    );

    let bomb_media = vec![BundleMediaInput::from_bytes(
        "bomb.bin",
        vec![0u8; 2 * 1024 * 1024],
    )];
    let bomb_input = BundleWriteInput {
        bundle_id: "bomb".into(),
        version_code: 1,
        created_utc: "2026-12-29T15:00:00Z".into(),
        vault: &vault,
        raw_markdown_by_path: &raw_map,
        media: &bomb_media,
        quizzes: &[],
        external_media: &[],
        signing_key: &kp,
    };
    let bomb = write_bundle_bytes(&bomb_input).unwrap();
    assert_eq!(
        verify_bundle_bytes(&bomb, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::ZipBombDetected
    );
}

#[test]
fn streaming_quizzes_roundtrip_and_tamper_rejection() {
    let (vault, raw_map) = sample_vault();
    let (kp, store) = make_keys();
    let tmp_dir = std::env::temp_dir().join(format!("noesis-bundle-quiz-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).unwrap();

    let file_quiz_json = r#"{"module_id":"systems-101","questions":[{"id":"q1"}]}"#;
    let bytes_quiz_json = r#"{"module_id":"algo_102","questions":[{"id":"q2"}]}"#;
    let nocode_quiz_json = r#"{"module_id":"general-review","questions":[]}"#;

    let quiz_file_path = tmp_dir.join("systems-101.json");
    std::fs::write(&quiz_file_path, file_quiz_json).unwrap();

    let quizzes = vec![
        BundleQuizInput::from_bytes("systems-101", "OLD 0000", b"{}".to_vec()),
        BundleQuizInput::from_file("systems-101", "CS 1003", &quiz_file_path),
        BundleQuizInput::from_bytes("algo_102", "CS 1004", bytes_quiz_json.as_bytes().to_vec()),
        BundleQuizInput::from_bytes(
            "general-review",
            "   ",
            nocode_quiz_json.as_bytes().to_vec(),
        ),
    ];
    let input = BundleWriteInput {
        bundle_id: "demo-quiz".into(),
        version_code: 12,
        created_utc: "2026-12-29T17:00:00Z".into(),
        vault: &vault,
        raw_markdown_by_path: &raw_map,
        media: &[],
        quizzes: &quizzes,
        external_media: &[],
        signing_key: &kp,
    };

    let b1 = write_bundle_bytes(&input).unwrap();
    let b2 = write_bundle_bytes(&input).unwrap();
    assert_eq!(b1, b2);

    let mut archive = ZipArchive::new(Cursor::new(&b1)).unwrap();
    let q_entry = archive.by_name("quizzes/systems-101.json").unwrap();
    assert_eq!(q_entry.compression(), CompressionMethod::Deflated);
    drop(q_entry);
    drop(archive);

    let limits = BundleLimits::default();
    let verified = verify_bundle_bytes(&b1, &store, &limits, Some(11)).unwrap();
    assert_eq!(verified.manifest.quiz_count, 3);
    assert_eq!(verified.manifest.quiz_index.len(), 2);
    assert_eq!(
        verified
            .manifest
            .quiz_index
            .get("CS 1003")
            .map(String::as_str),
        Some("systems-101")
    );
    assert_eq!(
        verified
            .manifest
            .quiz_index
            .get("CS 1004")
            .map(String::as_str),
        Some("algo_102")
    );
    assert_eq!(
        verified.read_quiz_json("systems-101").unwrap(),
        file_quiz_json
    );
    assert_eq!(
        verified.read_quiz_json("algo_102").unwrap(),
        bytes_quiz_json
    );
    assert_eq!(
        verified.read_quiz_json("general-review").unwrap(),
        nocode_quiz_json
    );
    assert_eq!(
        verified.read_quiz_json("../evil").unwrap_err().code,
        BundleErrorCode::PathTraversal
    );
    assert_eq!(
        verified.read_quiz_json("missing").unwrap_err().code,
        BundleErrorCode::MissingEntry
    );

    let out_file = tmp_dir.join("quiz.noesis");
    let mf = write_bundle_atomic(&out_file, &input, &store, &limits).unwrap();
    assert_eq!(mf.quiz_count, 3);

    let mut streamed = verify_bundle_streaming_file(&out_file, &store, &limits, Some(11)).unwrap();
    assert_eq!(
        streamed.read_quiz_json("systems-101").unwrap(),
        file_quiz_json
    );
    assert_eq!(
        streamed.read_quiz_json("algo_102").unwrap(),
        bytes_quiz_json
    );
    assert_eq!(
        streamed.read_quiz_json("general-review").unwrap(),
        nocode_quiz_json
    );
    assert_eq!(
        streamed.read_quiz_json("a/b").unwrap_err().code,
        BundleErrorCode::PathTraversal
    );

    for bad_id in ["", "../evil", "a/b", "bad.id"] {
        let bad_quizzes = vec![BundleQuizInput::from_bytes(
            bad_id,
            "CS 1003",
            b"{}".to_vec(),
        )];
        let bad_input = BundleWriteInput {
            bundle_id: "demo-bad-quiz".into(),
            version_code: 1,
            created_utc: "2026-12-29T17:00:00Z".into(),
            vault: &vault,
            raw_markdown_by_path: &raw_map,
            media: &[],
            quizzes: &bad_quizzes,
            external_media: &[],
            signing_key: &kp,
        };
        assert_eq!(
            write_bundle_bytes(&bad_input).unwrap_err().code,
            BundleErrorCode::PathTraversal
        );
    }

    let tampered_bytes = repack_zip(&b1, |items| {
        for (name, data, _) in items.iter_mut() {
            if name == "quizzes/systems-101.json" {
                data[0] ^= 0xff;
                break;
            }
        }
    });
    assert_eq!(
        verify_bundle_bytes(&tampered_bytes, &store, &limits, None)
            .unwrap_err()
            .code,
        BundleErrorCode::HashMismatch
    );
    let tampered_path = tmp_dir.join("quiz-tampered.noesis");
    std::fs::write(&tampered_path, &tampered_bytes).unwrap();
    let err = verify_bundle_streaming_file(&tampered_path, &store, &limits, None)
        .err()
        .unwrap();
    assert_eq!(err.code, BundleErrorCode::HashMismatch);

    let legacy_manifest_json = r#"{
        "schema_version": 2,
        "bundle_id": "legacy",
        "version_code": 1,
        "created_utc": "2026-12-29T15:00:00Z",
        "key_id": "key-2026",
        "note_count": 0,
        "media_count": 0,
        "course_index": {},
        "files": []
    }"#;
    let legacy: BundleManifest = serde_json::from_str(legacy_manifest_json).unwrap();
    assert_eq!(legacy.quiz_count, 0);
    assert!(legacy.quiz_index.is_empty());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
