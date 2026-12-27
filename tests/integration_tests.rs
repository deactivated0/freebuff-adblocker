use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use freebuff_patcher::backup::BackupManager;
use freebuff_patcher::patch::{self, SignatureState, ALL_PATCHES};
use freebuff_patcher::settings::{self, JsonParser, JsonValue};
use freebuff_patcher::check_elf_format;

fn temp_test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("freebuff_test_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("failed to create temp test dir");
    dir
}

fn synthetic_sample(patch_id: usize, rotated: bool) -> &'static [u8] {
    match (patch_id, rotated) {
        (1, false) => b"uJ=()=>{if(CA)return!0;",
        (1, true) => b"uJ=()=>{if(CA)return!0;",
        (2, false) => b"yyA=(H={})=>{if(H.isFreebuff??CA)return jH.info(\"[gravity] Ads: disable refused",
        (2, true) => b"xiA=(H={})=>{if(H.isFreebuff??CA)return bH.info(\"[gravity] Ads: disable refused",
        (3, false) => b"yRA={mode:\"DEFAULT\",adsEnabled:!0}",
        (3, true) => b"HpA={mode:\"DEFAULT\",adsEnabled:!0}",
        (4, false) => b"async function hY(H){let A=zL();if(!A)return jH.warn(\"[ads] No auth token",
        (4, true) => b"async function fR(H){let A=ZL();if(!A)return bH.warn(\"[ads] No auth token",
        (5, false) => b"async function iaL(H=fetch,A=ZM){let $=zL();if(!$)return\"control\";",
        (5, true) => b"async function naL(H=fetch,A=SE){let $=ZL();if(!$)return\"control\";",
        (6, false) => b"fzL=({ad:H,width:A,expanded:$=!1,chordHint:L,onToggle:_,onClick:f,onImpression:I})=>",
        (6, true) => b"UbL=({ad:H,width:A,expanded:$=!1,chordHint:L,onToggle:_,onClick:f,onImpression:I})=>",
        (7, false) => b"function dRL(H){let A=H.terminalHeight<=17;return!H.enabled||A&&!H.isFreeMode}",
        (7, true) => b"function jZL(H){let A=H.terminalHeight<=17;return!H.enabled||A&&!H.isFreeMode}",
        (8, false) => b"function IcA({width:H,variant:A,placementId:$=tX.cliSplash,enabled:L=st(\"cliSplash\"),getServed:_,open:f=Kf}){",
        (8, true) => b"function alA({width:H,variant:A,placementId:$=vP.cliSplash,enabled:L=D6(\"cliSplash\"),getServed:_,open:f=rf}){",
        (9, false) => b"function obA({placementId:H=tX.cliStatusline,enabled:A=st(\"cliStatusline\"),getServed:$,open:L=Kf,dealsLive:_}){",
        (9, true) => b"function xkA({placementId:H=vP.cliStatusline,enabled:A=D6(\"cliStatusline\"),getServed:$,open:L=rf,dealsLive:_}){",
        (10, false) => b"function vkH(H,A){return q4$[H]||G4$(A).has(H)}",
        (10, true) => b"function UnH(H,A){return $6$[H]||_6$(A).has(H)}",
        (11, false) => b"function FA$(H,A){if(H.questions.some((_)=>!wc.includes(_.kind)))return null;",
        (11, true) => b"function J_$(H,A){if(H.questions.some((_)=>!Gi.includes(_.kind)))return null;",
        (12, false) => b"let T=H.findIndex((B)=>B.id===\"review\");if(!_||!I||T<0)return H;let v=[...H];",
        (12, true) => b"let B=H.findIndex((C)=>C.id===\"review\");if(!_||!M||B<0)return H;let t=[...H];",
        (13, _) => b"function BJ(H){return H.type===\"sponsored-proposal\"}",
        (14, false) => b"function MA$(H,A){if(!H.show||H.questions.length===0)return null;",
        (14, true) => b"function eL$(H,A){if(!H.show||H.questions.length===0)return null;",
        (15, false) => b"_1$=({width:H})=>{let A=YU((L)=>L.survey);if(!YU((L)=>L.eligible)||!A||A.status!==\"asking\")return null;return Z(tiL,{state:A,width:H})};",
        (15, true) => b"iM$=({width:H})=>{let A=FJ((L)=>L.survey);if(!FJ((L)=>L.eligible)||!A||A.status!==\"asking\")return null;return O(SoL,{state:A,width:H})};",
        (16, false) => b"b0H=({ad:H,width:A,variant:$=\"card\",onClick:L,onImpression:_})=>",
        (16, true) => b"p1H=({ad:H,width:A,variant:$=\"card\",onClick:L,onImpression:_})=>",
        (17, false) => b"BeA=({ad:H,onClick:A,onImpression:$,arm:L=\"control\",expanded:_=!1,chordHint:f,panelRows:I=0,onToggle:D,onDockClick:E,onClose:M})=>",
        (17, true) => b"I$$=({ad:H,onClick:A,onImpression:$,arm:L=\"control\",expanded:_=!1,chordHint:f,panelRows:I=0,onToggle:D,onDockClick:E,onClose:M})=>",
        (18, false) => b"$kA=(H)=>{let A=H?.enabled??!0,$=H?.forceStart??!1,L=H?.provider??\"gravity\",_=H?.surface,f=H?.inline??!1",
        (18, true) => b"kL$=(H)=>{let A=H?.enabled??!0,$=H?.forceStart??!1,L=H?.provider??\"gravity\",_=H?.surface,f=H?.inline??!1",
        (19, false) => b"Z1H=({ad:H,width:A,selected:$,activateRef:L,reportClick:_=GDH,open:f=rf})=>",
        (19, true) => b"UUH=({ad:H,width:A,selected:$,activateRef:L,reportClick:_=nEH,open:f=pD})=>",
        (20, false) => b"function wMA(H){return dh$.concat(H.attribution?lh$:nh$,oh$)}",
        (20, true) => b"function vMA(H){return zh$.concat(H.attribution?rh$:sh$,th$)}",
        (21, false) => b"async function viA(H,A){let $=/^workspace:([0-9a-f-]{36})$/i.exec(H)?.[1],L=$?null:aGH(H);if(!L&&!$)return{status:\"unavailable\"};",
        (21, true) => b"async function awA(H,A){let $=/^workspace:([0-9a-f-]{36})$/i.exec(H)?.[1],L=$?null:vxH(H);if(!L&&!$)return{status:\"unavailable\"};",
        (22, false) => b"async function OA$(H){if(YA$)return;YA$=!0;try{let A=await KA$().getState(),$=H??Date.now(),",
        (22, true) => b"async function eM$(H){if(cM$)return;cM$=!0;try{let A=await dM$().getState(),$=H??Date.now(),",
        (23, false) => b"async function aRL(H){if(Zu)return;try{let A=sL();if(!A)return;let $=await ug(()=>fetch(`${YM}/api/v1/ads/engagement`",
        (23, true) => b"async function iRL(H){if(Qu)return;try{let A=rL();if(!A)return;let $=await tg(()=>fetch(`${XM}/api/v1/ads/engagement`",
        (24, false) => b"function KsL(H,A){let $=sL();if(!$)return;fetch(`${YM}/api/v1/ads/click-return`",
        (24, true) => b"function JsL(H,A){let $=rL();if(!$)return;fetch(`${XM}/api/v1/ads/click-return`",
        (25, false) => b"d0$=({block:H,availableWidth:A,run:$=null})=>",
        (25, true) => b"c0$=({block:H,availableWidth:A,run:$=null})=>",
        (26, _) => b"return async(_)=>{let f=$();if(!f)return;try{let I=await L(`${A}${",
        _ => unreachable!(),
    }
}

#[test]
fn test_all_26_patches_across_versions_and_length_invariant() {
    assert_eq!(ALL_PATCHES.len(), 26);
    for (i, p) in ALL_PATCHES.iter().enumerate() {
        assert_eq!(p.id, i + 1, "Patch ID should match 1-based index");
    }

    for rotated in [false, true] {
        let mut buf = Vec::new();
        for patch in &ALL_PATCHES {
            buf.extend_from_slice(b"var z=");
            buf.extend_from_slice(synthetic_sample(patch.id, rotated));
            buf.extend_from_slice(b"\n");
        }
        let orig_len = buf.len();
        let applied = patch::apply_patches_in_memory(&mut buf).expect("apply must succeed");
        assert_eq!(applied, 26);
        assert_eq!(buf.len(), orig_len);
        let scan = patch::scan_binary(&buf);
        for res in &scan {
            assert_eq!(res.state, SignatureState::AlreadyPatched);
        }
    }
}

#[test]
fn test_v0239_without_legacy_flags_applies_22_core_patches() {
    let mut buf = Vec::new();
    for patch in &ALL_PATCHES {
        if patch.legacy_only {
            continue;
        }
        buf.extend_from_slice(b"var z=");
        buf.extend_from_slice(synthetic_sample(patch.id, true));
        buf.extend_from_slice(b"\n");
    }

    let orig_len = buf.len();
    let scan_before = patch::scan_binary(&buf);
    for res in &scan_before {
        if res.patch.legacy_only {
            assert_eq!(res.state, SignatureState::NotApplicable);
        } else {
            assert_eq!(res.state, SignatureState::Unpatched);
        }
    }

    let applied = patch::apply_patches_in_memory(&mut buf).expect("v0.2.39 apply must succeed");
    assert_eq!(applied, 22);
    assert_eq!(buf.len(), orig_len);

    let scan_after = patch::scan_binary(&buf);
    for res in &scan_after {
        if res.patch.legacy_only {
            assert_eq!(res.state, SignatureState::NotApplicable);
        } else {
            assert_eq!(res.state, SignatureState::AlreadyPatched);
        }
    }
}

#[test]
fn test_missing_signature_aborts_patching() {
    let mut buf = Vec::new();
    for patch in &ALL_PATCHES {
        if patch.id == 5 {
            buf.extend_from_slice(b"SOMETHING_ELSE_ENTIRELY;");
            continue;
        }
        buf.extend_from_slice(b"var z=");
        buf.extend_from_slice(synthetic_sample(patch.id, true));
        buf.extend_from_slice(b";\n");
    }

    let scan = patch::scan_binary(&buf);
    assert_eq!(scan.len(), 26);
    let patch5_scan = scan.iter().find(|s| s.patch.id == 5).unwrap();
    assert_eq!(patch5_scan.state, SignatureState::Missing);

    let err = patch::apply_patches_in_memory(&mut buf).unwrap_err();
    assert!(
        err.contains("iaL_ad_policy_fetch") || err.contains("#5"),
        "Error message should mention missing patch #5: {}",
        err
    );
}

#[test]
fn test_ambiguous_signature_aborts_patching() {
    let mut buf = Vec::new();
    for patch in &ALL_PATCHES {
        buf.extend_from_slice(b"var z=");
        buf.extend_from_slice(synthetic_sample(patch.id, true));
        buf.extend_from_slice(b";\n");
        if patch.id == 1 {
            buf.extend_from_slice(b"var z2=");
            buf.extend_from_slice(synthetic_sample(patch.id, true));
            buf.extend_from_slice(b";\n");
        }
    }

    let scan = patch::scan_binary(&buf);
    let patch1_scan = scan.iter().find(|s| s.patch.id == 1).unwrap();
    assert_eq!(patch1_scan.state, SignatureState::Ambiguous);
    assert_eq!(patch1_scan.original_count, 2);

    let err = patch::apply_patches_in_memory(&mut buf).unwrap_err();
    assert!(
        err.contains("ambiguous") && err.contains("#1"),
        "Error message should report ambiguous patch #1: {}",
        err
    );
}

#[test]
fn test_idempotent_patching_and_detection() {
    let mut buf = Vec::new();
    for patch in &ALL_PATCHES {
        buf.extend_from_slice(b"/* start */ ");
        buf.extend_from_slice(synthetic_sample(patch.id, true));
        buf.extend_from_slice(b" /* end */\n");
    }

    let orig_len = buf.len();

    // 1st scan: all unpatched
    let scan1 = patch::scan_binary(&buf);
    for res in &scan1 {
        assert_eq!(res.state, SignatureState::Unpatched);
        assert_eq!(res.original_count, 1);
        assert_eq!(res.replacement_count, 0);
    }

    // Apply patches
    let applied = patch::apply_patches_in_memory(&mut buf).expect("first apply must succeed");
    assert_eq!(applied, 26);
    assert_eq!(buf.len(), orig_len, "Binary length must not change");

    // 2nd scan: all already patched
    let scan2 = patch::scan_binary(&buf);
    for res in &scan2 {
        assert_eq!(res.state, SignatureState::AlreadyPatched);
        assert_eq!(res.original_count, 0);
        assert_eq!(res.replacement_count, 1);
    }

    // 2nd apply: idempotent, 0 applied
    let reapplied = patch::apply_patches_in_memory(&mut buf).expect("second apply must succeed");
    assert_eq!(reapplied, 0);
    assert_eq!(buf.len(), orig_len);
}

#[test]
fn test_settings_preservation_and_update() {
    let dir = temp_test_dir("settings");
    let settings_path = dir.join("settings.json");

    let initial_json = r#"{
  "theme": "matrix-green",
  "fontSize": 15,
  "adsEnabled": true,
  "displayAds": ["banner", "dock", "splash"],
  "customKey": {
    "nestedKey": "keepMeIntact"
  }
}"#;
    fs::write(&settings_path, initial_json).unwrap();

    let initial_status = settings::inspect_settings(&settings_path).unwrap();
    assert_eq!(initial_status.ads_enabled, Some(true));
    assert_eq!(initial_status.display_ads.unwrap().len(), 3);
    assert_eq!(initial_status.is_fully_configured, false);

    let date_set = settings::update_settings_for_ad_removal(&settings_path).unwrap();
    assert_eq!(date_set.len(), 10); // YYYY-MM-DD

    let updated_status = settings::inspect_settings(&settings_path).unwrap();
    assert_eq!(updated_status.ads_enabled, Some(false));
    assert_eq!(updated_status.display_ads.unwrap(), Vec::<String>::new());
    assert_eq!(updated_status.display_ad_splash_hidden_on, Some(date_set));
    assert!(updated_status.is_fully_configured);

    // Verify other user settings were strictly preserved
    let updated_content = fs::read_to_string(&settings_path).unwrap();
    let mut parser = JsonParser::new(&updated_content);
    let root = parser.parse().unwrap();

    assert_eq!(root.get("theme"), Some(&JsonValue::String("matrix-green".to_string())));
    assert_eq!(root.get("fontSize"), Some(&JsonValue::Number(15.0)));
    let custom = root.get("customKey").unwrap();
    assert_eq!(custom.get("nestedKey"), Some(&JsonValue::String("keepMeIntact".to_string())));

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn test_backup_and_restore_operations() {
    let dir = temp_test_dir("backup");
    let binary_path = dir.join("freebuff");
    let settings_path = dir.join("settings.json");

    // Create synthetic binary with ELF header
    let mut bin_data = b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00ORIGINAL_BIN_CONTENT".to_vec();
    fs::write(&binary_path, &bin_data).unwrap();
    fs::set_permissions(&binary_path, fs::Permissions::from_mode(0o755)).unwrap();

    fs::write(&settings_path, b"{\"adsEnabled\": true}").unwrap();

    let bm = BackupManager::new(&binary_path, &settings_path);
    assert!(!bm.binary_backup_exists());
    assert!(!bm.settings_backup_exists());

    // 1. First backup creates files
    assert!(bm.backup_binary(false).unwrap());
    assert!(bm.backup_settings().unwrap());
    assert!(bm.binary_backup_exists());
    assert!(bm.settings_backup_exists());

    // Check backup permissions
    let bak_mode = fs::metadata(bm.binary_backup_path()).unwrap().permissions().mode() & 0o777;
    assert_eq!(bak_mode, 0o755);

    // 2. Second backup does NOT overwrite existing backup when same size or refresh=false
    assert!(!bm.backup_binary(false).unwrap());
    assert!(!bm.backup_settings().unwrap());

    // 3. Modify live binary and settings
    bin_data.extend_from_slice(b"_MODIFIED");
    bm.write_atomic_binary(&bin_data).unwrap();
    fs::write(&settings_path, b"{\"adsEnabled\": false}").unwrap();

    // Still preserved when refresh_if_size_differs = false (already patched)
    assert!(!bm.backup_binary(false).unwrap());

    let cur_bin = fs::read(&binary_path).unwrap();
    assert!(cur_bin.ends_with(b"_MODIFIED"));

    // 4. Restore
    bm.restore_binary().unwrap();
    bm.restore_settings().unwrap();

    let restored_bin = fs::read(&binary_path).unwrap();
    assert_eq!(restored_bin, b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00ORIGINAL_BIN_CONTENT");
    let restored_mode = fs::metadata(&binary_path).unwrap().permissions().mode() & 0o777;
    assert_eq!(restored_mode, 0o755);

    let restored_settings = fs::read_to_string(&settings_path).unwrap();
    assert_eq!(restored_settings, "{\"adsEnabled\": true}");

    // 5. Simulate upstream size-changing update: refresh_if_size_differs = true updates .bak
    let mut updated_bin = bin_data.clone();
    updated_bin.extend_from_slice(b"_NEW_UPSTREAM_VERSION");
    bm.write_atomic_binary(&updated_bin).unwrap();
    assert!(bm.backup_binary(true).unwrap());
    assert_eq!(fs::read(bm.binary_backup_path()).unwrap(), updated_bin);

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn test_elf_validation() {
    let dir = temp_test_dir("elf");
    let elf_file = dir.join("valid_elf");
    let fake_file = dir.join("fake_elf");
    let short_file = dir.join("short_file");

    // 64-bit Little Endian ELF
    let valid_elf_bytes = b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00";
    fs::write(&elf_file, valid_elf_bytes).unwrap();
    let res = check_elf_format(&elf_file).unwrap();
    assert!(res.contains("ELF 64-bit LSB"));

    // Windows PE / random file
    fs::write(&fake_file, b"MZ\x90\x00\x03\x00\x00\x00\x04\x00\x00\x00\xff\xff\x00\x00").unwrap();
    assert!(check_elf_format(&fake_file).is_err());

    // Truncated file (<16 bytes)
    fs::write(&short_file, b"\x7fELF").unwrap();
    assert!(check_elf_format(&short_file).is_err());

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn test_json_parser_robustness() {
    let json_text = r#"{
        "string": "hello \"world\"\n\t\u0041",
        "number_int": 42,
        "number_float": -123.456,
        "bool_true": true,
        "bool_false": false,
        "null_val": null,
        "empty_arr": [],
        "arr": [1, "two", false],
        "nested": {
            "inner": "value"
        }
    }"#;

    let mut parser = JsonParser::new(json_text);
    let val = parser.parse().expect("parsing must succeed");

    assert_eq!(val.get("string"), Some(&JsonValue::String("hello \"world\"\n\tA".to_string())));
    assert_eq!(val.get("number_int"), Some(&JsonValue::Number(42.0)));
    assert_eq!(val.get("number_float"), Some(&JsonValue::Number(-123.456)));
    assert_eq!(val.get("bool_true"), Some(&JsonValue::Bool(true)));
    assert_eq!(val.get("bool_false"), Some(&JsonValue::Bool(false)));
    assert_eq!(val.get("null_val"), Some(&JsonValue::Null));
    assert_eq!(val.get("empty_arr"), Some(&JsonValue::Array(Vec::new())));

    if let Some(JsonValue::Array(items)) = val.get("arr") {
        assert_eq!(items.len(), 3);
        assert_eq!(items[0], JsonValue::Number(1.0));
        assert_eq!(items[1], JsonValue::String("two".to_string()));
        assert_eq!(items[2], JsonValue::Bool(false));
    } else {
        panic!("expected array for 'arr'");
    }

    let nested = val.get("nested").expect("expected nested object");
    assert_eq!(nested.get("inner"), Some(&JsonValue::String("value".to_string())));
}
