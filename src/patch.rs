#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureState {
    Unpatched,
    AlreadyPatched,
    Missing,
    Ambiguous,
    /// Legacy-only signature removed in newer upstream Freebuff releases (e.g. v0.2.39+).
    NotApplicable,
}

#[derive(Debug, Clone, Copy)]
pub enum Token {
    /// Fixed literal byte sequence.
    Lit(&'static [u8]),
    /// Captures a minified JS identifier (`[A-Za-z0-9_$]{1..=8}`) into slot `0..6`.
    Cap(u8),
    /// Matches or emits the identifier previously captured in slot `0..6`.
    Backref(u8),
    /// Matches one or more `_` padding bytes inside a comment marker.
    Underscores,
}

#[derive(Debug, Clone, Copy)]
pub struct Pattern {
    pub tokens: &'static [Token],
    /// Index of a `Token::Lit` anchor within `tokens` used for fast scanning.
    pub anchor_idx: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Patch {
    pub id: usize,
    pub name: &'static str,
    pub surface: &'static str,
    pub description: &'static str,
    pub legacy_only: bool,
    pub orig: Pattern,
    pub repl: Pattern,
    pub repl_prefix: &'static [Token],
    /// When `Some(tag)`, inserts `/*{tag}...*/` between `repl_prefix` and `repl_suffix`.
    pub pad_tag: Option<&'static [u8]>,
    pub repl_suffix: &'static [Token],
}

pub const ALL_PATCHES: [Patch; 26] = [
    // Patch 01: Global adsEnabled gate in Freebuff mode
    Patch {
        id: 1,
        name: "uJ_global_ads_enabled",
        surface: "Ad Settings",
        description: "Bypass global adsEnabled logic in Freebuff mode (force false)",
        legacy_only: true,
        orig: Pattern {
            tokens: &[Token::Cap(0), Token::Lit(b"=()=>{if(CA)return!0;")],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[Token::Cap(0), Token::Lit(b"=()=>{if(CA)return!1;")],
            anchor_idx: 1,
        },
        repl_prefix: &[Token::Backref(0), Token::Lit(b"=()=>{if(CA)return!1;")],
        pad_tag: None,
        repl_suffix: &[],
    },
    // Patch 02: Disable ad refusal in free mode
    Patch {
        id: 2,
        name: "yyA_allow_ads_disable",
        surface: "Ad Settings",
        description: "Bypass refusal to disable ads in Freebuff mode",
        legacy_only: true,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=(H={})=>{if(H.isFreebuff??CA)return "),
                Token::Cap(1),
                Token::Lit(b".info(\"[gravity] Ads: disable refused"),
            ],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=(H={})=>{if(!1/*__________*/)return "),
                Token::Cap(1),
                Token::Lit(b".info(\"[gravity] Ads: disable refused"),
            ],
            anchor_idx: 1,
        },
        repl_prefix: &[
            Token::Backref(0),
            Token::Lit(b"=(H={})=>{if(!1/*__________*/)return "),
            Token::Backref(1),
            Token::Lit(b".info(\"[gravity] Ads: disable refused"),
        ],
        pad_tag: None,
        repl_suffix: &[],
    },
    // Patch 03: Default settings initialization
    Patch {
        id: 3,
        name: "yRA_default_settings",
        surface: "Ad Settings",
        description: "Set default settings initialization adsEnabled to false",
        legacy_only: true,
        orig: Pattern {
            tokens: &[Token::Cap(0), Token::Lit(b"={mode:\"DEFAULT\",adsEnabled:!0}")],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[Token::Cap(0), Token::Lit(b"={mode:\"DEFAULT\",adsEnabled:!1}")],
            anchor_idx: 1,
        },
        repl_prefix: &[Token::Backref(0), Token::Lit(b"={mode:\"DEFAULT\",adsEnabled:!1}")],
        pad_tag: None,
        repl_suffix: &[],
    },
    // Patch 04: Central ad request network dispatcher
    Patch {
        id: 4,
        name: "hY_ad_request_network",
        surface: "Ad Requests",
        description: "Central ad request builder returns null immediately (no network calls)",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H){let A="),
                Token::Cap(1),
                Token::Lit(b"();if(!A)return "),
                Token::Cap(2),
                Token::Lit(b".warn(\"[ads] No auth token"),
            ],
            anchor_idx: 6,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H){return null;/*"),
                Token::Underscores,
                Token::Lit(b"*/return "),
                Token::Cap(2),
                Token::Lit(b".warn(\"[ads] No auth token"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"async function "),
            Token::Backref(0),
            Token::Lit(b"(H){return null;"),
        ],
        pad_tag: Some(b""),
        repl_suffix: &[
            Token::Lit(b"return "),
            Token::Backref(2),
            Token::Lit(b".warn(\"[ads] No auth token"),
        ],
    },
    // Patch 05: Ad policy & dock arm network fetch
    Patch {
        id: 5,
        name: "iaL_ad_policy_fetch",
        surface: "Ad Requests",
        description: "Ad policy and dock arm fetch returns control without network calls",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H=fetch,A="),
                Token::Cap(1),
                Token::Lit(b"){let $="),
                Token::Cap(2),
                Token::Lit(b"();if(!$)return\"control\";"),
            ],
            anchor_idx: 6,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H=fetch,A="),
                Token::Cap(1),
                Token::Lit(b"){return\"control\";/*f05"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 4,
        },
        repl_prefix: &[
            Token::Lit(b"async function "),
            Token::Backref(0),
            Token::Lit(b"(H=fetch,A="),
            Token::Backref(1),
            Token::Lit(b"){return\"control\";"),
        ],
        pad_tag: Some(b"f05"),
        repl_suffix: &[],
    },
    // Patch 06: Expandable dock ad component
    Patch {
        id: 6,
        name: "fzL_dock_ad_component",
        surface: "Dock Ads",
        description: "Expandable dock ad UI component returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=({ad:H,width:A,expanded:$=!1,chordHint:L,onToggle:_,onClick:f,onImpression:I})=>"),
            ],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=()=>null,"),
                Token::Backref(0),
                Token::Lit(b"_=(/*d06"),
                Token::Underscores,
                Token::Lit(b"*/)=>"),
            ],
            anchor_idx: 3,
        },
        repl_prefix: &[
            Token::Backref(0),
            Token::Lit(b"=()=>null,"),
            Token::Backref(0),
            Token::Lit(b"_=("),
        ],
        pad_tag: Some(b"d06"),
        repl_suffix: &[Token::Lit(b")=>")],
    },
    // Patch 07: Composer & inline response ads gate
    Patch {
        id: 7,
        name: "dRL_composer_inline_gate",
        surface: "Composer & Inline Ads",
        description: "Force ad suppression gate true for composer and inline response ads",
        legacy_only: true,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H){let A=H.terminalHeight<=17;return!H.enabled||A&&!H.isFreeMode}"),
            ],
            anchor_idx: 2,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H){return!0;}/*g07"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[Token::Lit(b"function "), Token::Backref(0), Token::Lit(b"(H){return!0;}")],
        pad_tag: Some(b"g07"),
        repl_suffix: &[],
    },
    // Patch 08: Splash ad UI component
    Patch {
        id: 8,
        name: "IcA_splash_ad_component",
        surface: "Splash Ads",
        description: "Splash ad UI component returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"({width:H,variant:A,placementId:$="),
                Token::Cap(1),
                Token::Lit(b".cliSplash,enabled:L="),
                Token::Cap(2),
                Token::Lit(b"(\"cliSplash\"),getServed:_,open:f="),
                Token::Cap(3),
                Token::Lit(b"}){"),
            ],
            anchor_idx: 6,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(){return null}function "),
                Token::Backref(0),
                Token::Lit(b"_(/*s08"),
                Token::Underscores,
                Token::Lit(b"*/){"),
            ],
            anchor_idx: 4,
        },
        repl_prefix: &[
            Token::Lit(b"function "),
            Token::Backref(0),
            Token::Lit(b"(){return null}function "),
            Token::Backref(0),
            Token::Lit(b"_("),
        ],
        pad_tag: Some(b"s08"),
        repl_suffix: &[Token::Lit(b"){")],
    },
    // Patch 09: Statusline ad UI component
    Patch {
        id: 9,
        name: "obA_statusline_ad_component",
        surface: "Statusline Ads",
        description: "Statusline ad UI component returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"({placementId:H="),
                Token::Cap(1),
                Token::Lit(b".cliStatusline,enabled:A="),
                Token::Cap(2),
                Token::Lit(b"(\"cliStatusline\"),getServed:$,open:L="),
                Token::Cap(3),
                Token::Lit(b",dealsLive:_}){"),
            ],
            anchor_idx: 6,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(){return null}function "),
                Token::Backref(0),
                Token::Lit(b"_(/*s09"),
                Token::Underscores,
                Token::Lit(b"*/){"),
            ],
            anchor_idx: 4,
        },
        repl_prefix: &[
            Token::Lit(b"function "),
            Token::Backref(0),
            Token::Lit(b"(){return null}function "),
            Token::Backref(0),
            Token::Lit(b"_("),
        ],
        pad_tag: Some(b"s09"),
        repl_suffix: &[Token::Lit(b"){")],
    },
    // Patch 10: Display ads active registry checker
    Patch {
        id: 10,
        name: "vkH_display_ads_active",
        surface: "Statusline & Splash Ads",
        description: "Display ads active checker returns false for all placements",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){return "),
                Token::Cap(1),
                Token::Lit(b"[H]||"),
                Token::Cap(2),
                Token::Lit(b"(A).has(H)}"),
            ],
            anchor_idx: 6,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){return!1;}/*a10"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"function "),
            Token::Backref(0),
            Token::Lit(b"(H,A){return!1;}"),
        ],
        pad_tag: Some(b"a10"),
        repl_suffix: &[],
    },
    // Patch 11: Sponsored survey builder
    Patch {
        id: 11,
        name: "FA$_sponsored_survey",
        surface: "Sponsored Surveys",
        description: "Sponsored survey builder returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){if(H.questions.some((_)=>!"),
                Token::Cap(1),
                Token::Lit(b".includes(_.kind)))return null;"),
            ],
            anchor_idx: 4,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){return null;/*s11"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"function "),
            Token::Backref(0),
            Token::Lit(b"(H,A){return null;"),
        ],
        pad_tag: Some(b"s11"),
        repl_suffix: &[],
    },
    // Patch 12: Partner review injection in slash command suggestions
    Patch {
        id: 12,
        name: "r0$_partner_slash_ad",
        surface: "Partner Ads",
        description: "Suppress partner review ad injection in slash command suggestions menu",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"let "),
                Token::Cap(0),
                Token::Lit(b"=H.findIndex(("),
                Token::Cap(1),
                Token::Lit(b")=>"),
                Token::Backref(1),
                Token::Lit(b".id===\"review\");if(!_||!"),
                Token::Cap(2),
                Token::Lit(b"||"),
                Token::Backref(0),
                Token::Lit(b"<0)return H;let "),
                Token::Cap(3),
                Token::Lit(b"=[...H];"),
            ],
            anchor_idx: 6,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"return H;let "),
                Token::Cap(3),
                Token::Lit(b"=[...H];/*p12"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"return H;let "),
            Token::Backref(3),
            Token::Lit(b"=[...H];"),
        ],
        pad_tag: Some(b"p12"),
        repl_suffix: &[],
    },
    // Patch 13: Sponsored task dock / proposal classifier
    Patch {
        id: 13,
        name: "BJ_sponsored_proposal_dock",
        surface: "Sponsored Task Docks",
        description: "Sponsored proposal classifier returns false",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H){return H.type===\"sponsored-proposal\"}"),
            ],
            anchor_idx: 2,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H){return!1;}/*p13"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[Token::Lit(b"function "), Token::Backref(0), Token::Lit(b"(H){return!1;}")],
        pad_tag: Some(b"p13"),
        repl_suffix: &[],
    },
    // Patch 14: Developer profile survey questions builder
    Patch {
        id: 14,
        name: "MA$_developer_survey",
        surface: "Developer Surveys",
        description: "Developer profile survey builder returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){if(!H.show||H.questions.length===0)return null;"),
            ],
            anchor_idx: 2,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){return null;/*d14"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"function "),
            Token::Backref(0),
            Token::Lit(b"(H,A){return null;"),
        ],
        pad_tag: Some(b"d14"),
        repl_suffix: &[],
    },
    // Patch 15: Survey box UI component
    Patch {
        id: 15,
        name: "_1$_survey_box_component",
        surface: "Survey UI Component",
        description: "Survey box UI component returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=({width:H})=>{let A="),
                Token::Cap(1),
                Token::Lit(b"((L)=>L.survey);if(!"),
                Token::Backref(1),
                Token::Lit(b"((L)=>L.eligible)||!A||A.status!==\"asking\")return null;return "),
                Token::Cap(2),
                Token::Lit(b"("),
                Token::Cap(3),
                Token::Lit(b",{state:A,width:H})};"),
            ],
            anchor_idx: 5,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=()=>null/*b15"),
                Token::Underscores,
                Token::Lit(b"*/;"),
            ],
            anchor_idx: 1,
        },
        repl_prefix: &[Token::Backref(0), Token::Lit(b"=()=>null")],
        pad_tag: Some(b"b15"),
        repl_suffix: &[Token::Lit(b";")],
    },
    // Patch 16: Ad card / inline / link box renderer (renders `Ad [Report N]` / `Ad` boxes)
    Patch {
        id: 16,
        name: "p1H_ad_card_inline_component",
        surface: "Card & Inline Ad Boxes",
        description: "Card, inline, and link ad box renderer returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=({ad:H,width:A,variant:$=\"card\",onClick:L,onImpression:_})=>"),
            ],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=()=>null,"),
                Token::Backref(0),
                Token::Lit(b"_=(/*c16"),
                Token::Underscores,
                Token::Lit(b"*/)=>"),
            ],
            anchor_idx: 3,
        },
        repl_prefix: &[
            Token::Backref(0),
            Token::Lit(b"=()=>null,"),
            Token::Backref(0),
            Token::Lit(b"_=("),
        ],
        pad_tag: Some(b"c16"),
        repl_suffix: &[Token::Lit(b")=>")],
    },
    // Patch 17: Bottom dock ad wrapper (renders either card ad or expandable dock)
    Patch {
        id: 17,
        name: "I$$_ad_dock_wrapper_component",
        surface: "Bottom Dock Ad Wrapper",
        description: "Bottom dock ad wrapper returns null across control and expandable arms",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=({ad:H,onClick:A,onImpression:$,arm:L=\"control\",expanded:_=!1,chordHint:f,panelRows:I=0,onToggle:D,onDockClick:E,onClose:M})=>"),
            ],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=()=>null,"),
                Token::Backref(0),
                Token::Lit(b"_=(/*w17"),
                Token::Underscores,
                Token::Lit(b"*/)=>"),
            ],
            anchor_idx: 3,
        },
        repl_prefix: &[
            Token::Backref(0),
            Token::Lit(b"=()=>null,"),
            Token::Backref(0),
            Token::Lit(b"_=("),
        ],
        pad_tag: Some(b"w17"),
        repl_suffix: &[Token::Lit(b")=>")],
    },
    // Patch 18: Master useAds React hook kill-switch
    Patch {
        id: 18,
        name: "kL$_use_ads_hook_disable",
        surface: "Ad Hook Dispatcher",
        description: "Disable enabled, forceStart, and inline flags in master useAds hook",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=(H)=>{let A=H?.enabled??!0,$=H?.forceStart??!1,L=H?.provider??\"gravity\",_=H?.surface,f=H?.inline??!1"),
            ],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=(H)=>{let A=!1/*k18_____*/,$=!1/*___________*/,L=H?.provider??\"gravity\",_=H?.surface,f=!1/*_______*/"),
            ],
            anchor_idx: 1,
        },
        repl_prefix: &[
            Token::Backref(0),
            Token::Lit(b"=(H)=>{let A=!1/*k18_____*/,$=!1/*___________*/,L=H?.provider??\"gravity\",_=H?.surface,f=!1/*_______*/"),
        ],
        pad_tag: None,
        repl_suffix: &[],
    },
    // Patch 19: Partner ad line banner component (composer intent & slash menu items)
    Patch {
        id: 19,
        name: "UUH_partner_ad_line_component",
        surface: "Partner Ad Banner",
        description: "Partner ad line UI component returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=({ad:H,width:A,selected:$,activateRef:L,reportClick:_="),
                Token::Cap(1),
                Token::Lit(b",open:f="),
                Token::Cap(2),
                Token::Lit(b"})=>"),
            ],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=()=>null,"),
                Token::Backref(0),
                Token::Lit(b"_=(/*p19"),
                Token::Underscores,
                Token::Lit(b"*/)=>"),
            ],
            anchor_idx: 3,
        },
        repl_prefix: &[
            Token::Backref(0),
            Token::Lit(b"=()=>null,"),
            Token::Backref(0),
            Token::Lit(b"_=("),
        ],
        pad_tag: Some(b"p19"),
        repl_suffix: &[Token::Lit(b")=>")],
    },
    // Patch 20: Remove Codebuff commit attribution guidance from run_terminal_command description
    Patch {
        id: 20,
        name: "wMA_commit_attribution",
        surface: "Commit Attribution",
        description: "Always use the no-attribution footer text in wMA (no Generated with Codebuff / Co-Authored-By guidance)",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H){return "),
                Token::Cap(1),
                Token::Lit(b".concat(H.attribution?"),
                Token::Cap(2),
                Token::Lit(b":"),
                Token::Cap(3),
            ],
            anchor_idx: 4,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H){return "),
                Token::Cap(1),
                Token::Lit(b".concat("),
                Token::Cap(3),
                Token::Lit(b"/*a20"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 4,
        },
        repl_prefix: &[
            Token::Lit(b"function "),
            Token::Backref(0),
            Token::Lit(b"(H){return "),
            Token::Backref(1),
            Token::Lit(b".concat("),
            Token::Backref(3),
        ],
        pad_tag: Some(b"a20"),
        repl_suffix: &[],
    },
    // Patch 21: Sponsored proposal polling network fetch (GET /api/v1/ads/proposal)
    Patch {
        id: 21,
        name: "awA_sponsored_proposal_fetch",
        surface: "Sponsored Task Docks",
        description: "Short-circuit sponsored proposal polling endpoint to return absent without network calls",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){let $=/^workspace:([0-9a-f-]{36})$/i.exec(H)?.[1],L=$?null:"),
                Token::Cap(1),
                Token::Lit(b"(H);if(!L&&!$)return{status:\"unavailable\"};"),
            ],
            anchor_idx: 2,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){return{status:\"absent\"};/*p21"),
                Token::Underscores,
                Token::Lit(b"*/"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"async function "),
            Token::Backref(0),
            Token::Lit(b"(H,A){return{status:\"absent\"};"),
        ],
        pad_tag: Some(b"p21"),
        repl_suffix: &[],
    },
    // Patch 22: Survey startup fetcher (blocks GET /api/profile-survey & GET /api/sponsored-survey)
    Patch {
        id: 22,
        name: "eM$_profile_survey_start",
        surface: "Survey Network",
        description: "Return immediately from survey startup loader to block profile and sponsored survey requests",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H){if("),
                Token::Cap(1),
                Token::Lit(b")return;"),
                Token::Backref(1),
                Token::Lit(b"=!0;try{let A=await "),
                Token::Cap(2),
                Token::Lit(b"().getState(),$=H??Date.now(),"),
            ],
            anchor_idx: 8,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H){return;/*"),
                Token::Underscores,
                Token::Lit(b"*/"),
                Token::Cap(1),
                Token::Lit(b"=!0;try{let A=await "),
                Token::Cap(2),
                Token::Lit(b"().getState(),$=H??Date.now(),"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"async function "),
            Token::Backref(0),
            Token::Lit(b"(H){return;"),
        ],
        pad_tag: Some(b""),
        repl_suffix: &[
            Token::Backref(1),
            Token::Lit(b"=!0;try{let A=await "),
            Token::Backref(2),
            Token::Lit(b"().getState(),$=H??Date.now(),"),
        ],
    },
    // Patch 23: Ad engagement telemetry reporter (POST /api/v1/ads/engagement)
    Patch {
        id: 23,
        name: "iRL_ad_engagement_post",
        surface: "Ad Telemetry",
        description: "Return immediately from ad engagement POST reporter",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H){if("),
                Token::Cap(1),
                Token::Lit(b")return;try{let A="),
                Token::Cap(2),
                Token::Lit(b"();if(!A)return;let $=await "),
                Token::Cap(3),
                Token::Lit(b"(()=>fetch(`${"),
                Token::Cap(4),
                Token::Lit(b"}/api/v1/ads/engagement`"),
            ],
            anchor_idx: 10,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"async function "),
                Token::Cap(0),
                Token::Lit(b"(H){return;/*"),
                Token::Underscores,
                Token::Lit(b"*/try{let A="),
                Token::Cap(2),
                Token::Lit(b"();if(!A)return;let $=await "),
                Token::Cap(3),
                Token::Lit(b"(()=>fetch(`${"),
                Token::Cap(4),
                Token::Lit(b"}/api/v1/ads/engagement`"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"async function "),
            Token::Backref(0),
            Token::Lit(b"(H){return;"),
        ],
        pad_tag: Some(b""),
        repl_suffix: &[
            Token::Lit(b"try{let A="),
            Token::Backref(2),
            Token::Lit(b"();if(!A)return;let $=await "),
            Token::Backref(3),
            Token::Lit(b"(()=>fetch(`${"),
            Token::Backref(4),
            Token::Lit(b"}/api/v1/ads/engagement`"),
        ],
    },
    // Patch 24: Ad click-return telemetry reporter (POST /api/v1/ads/click-return)
    Patch {
        id: 24,
        name: "JsL_ad_click_return_post",
        surface: "Ad Telemetry",
        description: "Return immediately from ad click-return POST reporter",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){let $="),
                Token::Cap(1),
                Token::Lit(b"();if(!$)return;fetch(`${"),
                Token::Cap(2),
                Token::Lit(b"}/api/v1/ads/click-return`"),
            ],
            anchor_idx: 6,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"function "),
                Token::Cap(0),
                Token::Lit(b"(H,A){return;/*c24"),
                Token::Underscores,
                Token::Lit(b"*/fetch(`${"),
                Token::Cap(2),
                Token::Lit(b"}/api/v1/ads/click-return`"),
            ],
            anchor_idx: 2,
        },
        repl_prefix: &[
            Token::Lit(b"function "),
            Token::Backref(0),
            Token::Lit(b"(H,A){return;"),
        ],
        pad_tag: Some(b"c24"),
        repl_suffix: &[
            Token::Lit(b"fetch(`${"),
            Token::Backref(2),
            Token::Lit(b"}/api/v1/ads/click-return`"),
        ],
    },
    // Patch 25: Sponsored proposal block UI component
    Patch {
        id: 25,
        name: "c0$_sponsored_proposal_block",
        surface: "Sponsored Task Docks",
        description: "Sponsored proposal dock UI block component returns null immediately",
        legacy_only: false,
        orig: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=({block:H,availableWidth:A,run:$=null})=>"),
            ],
            anchor_idx: 1,
        },
        repl: Pattern {
            tokens: &[
                Token::Cap(0),
                Token::Lit(b"=()=>null,"),
                Token::Backref(0),
                Token::Lit(b"_=(/*b25"),
                Token::Underscores,
                Token::Lit(b"*/)=>"),
            ],
            anchor_idx: 3,
        },
        repl_prefix: &[
            Token::Backref(0),
            Token::Lit(b"=()=>null,"),
            Token::Backref(0),
            Token::Lit(b"_=("),
        ],
        pad_tag: Some(b"b25"),
        repl_suffix: &[Token::Lit(b")=>")],
    },
    // Patch 26: Survey events telemetry sender (POST /api/survey-events)
    Patch {
        id: 26,
        name: "BaL_survey_events_post",
        surface: "Survey Network",
        description: "Return immediately inside survey events POST sender",
        legacy_only: false,
        orig: Pattern {
            tokens: &[Token::Lit(b"return async(_)=>{let f=$();if(!f)return;try{let I=await L(`${A}${")],
            anchor_idx: 0,
        },
        repl: Pattern {
            tokens: &[
                Token::Lit(b"return async(_)=>{return;/*e26"),
                Token::Underscores,
                Token::Lit(b"*/try{let I=await L(`${A}${"),
            ],
            anchor_idx: 0,
        },
        repl_prefix: &[Token::Lit(b"return async(_)=>{return;")],
        pad_tag: Some(b"e26"),
        repl_suffix: &[Token::Lit(b"try{let I=await L(`${A}${")],
    },
];

type Captures = [Option<(usize, usize)>; 6];

#[derive(Debug, Clone)]
pub struct PatternMatch {
    pub start: usize,
    pub end: usize,
    pub caps: Captures,
}

#[derive(Debug, Clone)]
pub struct PatchScanResult {
    pub patch: Patch,
    pub state: SignatureState,
    pub original_offset: Option<usize>,
    pub original_len: Option<usize>,
    pub original_caps: Captures,
    pub original_count: usize,
    pub replacement_offset: Option<usize>,
    pub replacement_count: usize,
}

#[inline]
fn is_js_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

fn match_pattern_at_anchor(data: &[u8], pattern: &Pattern, anchor_pos: usize) -> Option<PatternMatch> {
    let tokens = pattern.tokens;
    let anchor_lit = match tokens[pattern.anchor_idx] {
        Token::Lit(s) => s,
        _ => return None,
    };

    let mut caps: Captures = [None; 6];

    // 1. Walk backwards for tokens[..anchor_idx]
    let mut left = anchor_pos;
    for &tok in tokens[..pattern.anchor_idx].iter().rev() {
        match tok {
            Token::Lit(lit) => {
                if left < lit.len() || &data[left - lit.len()..left] != lit {
                    return None;
                }
                left -= lit.len();
            }
            Token::Cap(slot) | Token::Backref(slot) => {
                let end = left;
                let mut start = left;
                while start > 0 && (end - start) < 8 && is_js_ident_byte(data[start - 1]) {
                    start -= 1;
                }
                if start == end || (start > 0 && is_js_ident_byte(data[start - 1])) {
                    return None;
                }
                let idx = slot as usize;
                if let Some((prev_s, prev_e)) = caps[idx] {
                    if &data[start..end] != &data[prev_s..prev_e] {
                        return None;
                    }
                } else {
                    caps[idx] = Some((start, end));
                }
                left = start;
            }
            Token::Underscores => return None,
        }
    }

    // Enforce left identifier boundary when pattern begins with a variable capture
    if matches!(tokens[0], Token::Cap(_) | Token::Backref(_))
        && left > 0
        && is_js_ident_byte(data[left - 1])
    {
        return None;
    }

    // 2. Walk forwards from anchor end for tokens[anchor_idx + 1..]
    let mut right = anchor_pos + anchor_lit.len();
    for &tok in &tokens[pattern.anchor_idx + 1..] {
        match tok {
            Token::Lit(lit) => {
                if right + lit.len() > data.len() || &data[right..right + lit.len()] != lit {
                    return None;
                }
                right += lit.len();
            }
            Token::Cap(slot) | Token::Backref(slot) => {
                let start = right;
                let mut end = right;
                while end < data.len() && (end - start) < 8 && is_js_ident_byte(data[end]) {
                    end += 1;
                }
                if start == end || (end < data.len() && is_js_ident_byte(data[end])) {
                    return None;
                }
                let idx = slot as usize;
                if let Some((prev_s, prev_e)) = caps[idx] {
                    if &data[start..end] != &data[prev_s..prev_e] {
                        return None;
                    }
                } else {
                    caps[idx] = Some((start, end));
                }
                right = end;
            }
            Token::Underscores => {
                let start = right;
                while right < data.len() && data[right] == b'_' {
                    right += 1;
                }
                if right == start {
                    return None;
                }
            }
        }
    }

    Some(PatternMatch {
        start: left,
        end: right,
        caps,
    })
}

pub fn find_pattern_matches(data: &[u8], pattern: &Pattern) -> Vec<PatternMatch> {
    let anchor = match pattern.tokens[pattern.anchor_idx] {
        Token::Lit(s) => s,
        _ => return Vec::new(),
    };
    if anchor.is_empty() || data.len() < anchor.len() {
        return Vec::new();
    }

    let first = anchor[0];
    let anchor_len = anchor.len();
    let mut matches = Vec::new();
    let mut offset = 0;

    while offset + anchor_len <= data.len() {
        let search_end = data.len() - anchor_len + 1;
        let Some(rel) = data[offset..search_end].iter().position(|&b| b == first) else {
            break;
        };
        let pos = offset + rel;
        if &data[pos..pos + anchor_len] == anchor {
            if let Some(m) = match_pattern_at_anchor(data, pattern, pos) {
                matches.push(m);
            }
        }
        offset = pos + 1;
    }

    matches
}

pub fn build_replacement(data: &[u8], patch: &Patch, m: &PatternMatch) -> Result<Vec<u8>, String> {
    let orig_len = m.end - m.start;
    let mut prefix = Vec::with_capacity(orig_len);
    for &tok in patch.repl_prefix {
        match tok {
            Token::Lit(s) => prefix.extend_from_slice(s),
            Token::Backref(slot) => {
                let (cs, ce) = m.caps[slot as usize]
                    .ok_or_else(|| format!("Missing capture slot {} for patch #{}", slot, patch.id))?;
                prefix.extend_from_slice(&data[cs..ce]);
            }
            Token::Cap(_) | Token::Underscores => {
                return Err(format!("Unsupported token in replacement for patch #{}", patch.id));
            }
        }
    }

    let mut suffix = Vec::new();
    for &tok in patch.repl_suffix {
        match tok {
            Token::Lit(s) => suffix.extend_from_slice(s),
            Token::Backref(slot) => {
                let (cs, ce) = m.caps[slot as usize]
                    .ok_or_else(|| format!("Missing capture slot {} for patch #{}", slot, patch.id))?;
                suffix.extend_from_slice(&data[cs..ce]);
            }
            Token::Cap(_) | Token::Underscores => {
                return Err(format!("Unsupported token in replacement suffix for patch #{}", patch.id));
            }
        }
    }

    let mut out = prefix;
    if let Some(tag) = patch.pad_tag {
        let fixed = out.len() + 2 + tag.len() + 2 + suffix.len();
        if orig_len <= fixed {
            return Err(format!(
                "Patch #{} ({}) has insufficient padding room: orig {} <= fixed {}",
                patch.id, patch.name, orig_len, fixed
            ));
        }
        let pad_underscores = orig_len - fixed;
        out.extend_from_slice(b"/*");
        out.extend_from_slice(tag);
        out.resize(out.len() + pad_underscores, b'_');
        out.extend_from_slice(b"*/");
    } else if out.len() + suffix.len() != orig_len {
        return Err(format!(
            "Length mismatch for patch #{} ({}): orig {} != repl {}",
            patch.id,
            patch.name,
            orig_len,
            out.len() + suffix.len()
        ));
    }

    out.extend_from_slice(&suffix);
    if out.len() != orig_len {
        return Err(format!(
            "Final length invariant violated for patch #{}: {} != {}",
            patch.id,
            out.len(),
            orig_len
        ));
    }

    Ok(out)
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    let first = needle[0];
    let nlen = needle.len();
    let mut off = 0;
    while off + nlen <= haystack.len() {
        let search_end = haystack.len() - nlen + 1;
        let Some(rel) = haystack[off..search_end].iter().position(|&b| b == first) else {
            break;
        };
        let pos = off + rel;
        if &haystack[pos..pos + nlen] == needle {
            return true;
        }
        off = pos + 1;
    }
    false
}

pub fn scan_binary(data: &[u8]) -> Vec<PatchScanResult> {
    // Freebuff >= v0.2.39 removed `adsEnabled` and `isFreeMode` legacy toggle checks upstream.
    let has_legacy_flags =
        contains_subslice(data, b"adsEnabled") || contains_subslice(data, b"isFreeMode");

    ALL_PATCHES
        .iter()
        .map(|patch| {
            let orig_matches = find_pattern_matches(data, &patch.orig);
            let repl_matches = find_pattern_matches(data, &patch.repl);

            let orig_count = orig_matches.len();
            let repl_count = repl_matches.len();

            let state = if orig_count == 1 && repl_count == 0 {
                SignatureState::Unpatched
            } else if orig_count == 0 && repl_count == 1 {
                SignatureState::AlreadyPatched
            } else if orig_count > 1 || repl_count > 1 || (orig_count > 0 && repl_count > 0) {
                SignatureState::Ambiguous
            } else if patch.legacy_only && !has_legacy_flags {
                SignatureState::NotApplicable
            } else {
                SignatureState::Missing
            };

            let (orig_off, orig_len, orig_caps) = if let Some(first) = orig_matches.first() {
                (Some(first.start), Some(first.end - first.start), first.caps)
            } else {
                (None, None, [None; 6])
            };

            let repl_off = repl_matches.first().map(|m| m.start);

            PatchScanResult {
                patch: *patch,
                state,
                original_offset: orig_off,
                original_len: orig_len,
                original_caps: orig_caps,
                original_count: orig_count,
                replacement_offset: repl_off,
                replacement_count: repl_count,
            }
        })
        .collect()
}

pub fn apply_patches_in_memory(data: &mut [u8]) -> Result<usize, String> {
    let scan = scan_binary(data);

    // Pre-validate every patch state and construct exact replacement slices before mutating `data`
    let mut planned: Vec<(usize, Vec<u8>)> = Vec::new();
    for res in &scan {
        match res.state {
            SignatureState::Unpatched => {
                let start = res.original_offset.unwrap();
                let len = res.original_len.unwrap();
                let m = PatternMatch {
                    start,
                    end: start + len,
                    caps: res.original_caps,
                };
                let repl_bytes = build_replacement(data, &res.patch, &m)?;
                planned.push((start, repl_bytes));
            }
            SignatureState::AlreadyPatched | SignatureState::NotApplicable => {}
            SignatureState::Ambiguous => {
                return Err(format!(
                    "Signature #{} ({}) is ambiguous: found {} originals, {} replacements",
                    res.patch.id, res.patch.name, res.original_count, res.replacement_count
                ));
            }
            SignatureState::Missing => {
                return Err(format!(
                    "Signature #{} ({}) was not found in the binary",
                    res.patch.id, res.patch.name
                ));
            }
        }
    }

    let applied = planned.len();
    for (start, repl_bytes) in planned {
        data[start..start + repl_bytes.len()].copy_from_slice(&repl_bytes);
    }

    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_0236_sample(patch_id: usize) -> &'static [u8] {
        match patch_id {
            1 => b"uJ=()=>{if(CA)return!0;",
            2 => b"yyA=(H={})=>{if(H.isFreebuff??CA)return jH.info(\"[gravity] Ads: disable refused",
            3 => b"yRA={mode:\"DEFAULT\",adsEnabled:!0}",
            4 => b"async function hY(H){let A=zL();if(!A)return jH.warn(\"[ads] No auth token",
            5 => b"async function iaL(H=fetch,A=ZM){let $=zL();if(!$)return\"control\";",
            6 => b"fzL=({ad:H,width:A,expanded:$=!1,chordHint:L,onToggle:_,onClick:f,onImpression:I})=>",
            7 => b"function dRL(H){let A=H.terminalHeight<=17;return!H.enabled||A&&!H.isFreeMode}",
            8 => b"function IcA({width:H,variant:A,placementId:$=tX.cliSplash,enabled:L=st(\"cliSplash\"),getServed:_,open:f=Kf}){",
            9 => b"function obA({placementId:H=tX.cliStatusline,enabled:A=st(\"cliStatusline\"),getServed:$,open:L=Kf,dealsLive:_}){",
            10 => b"function vkH(H,A){return q4$[H]||G4$(A).has(H)}",
            11 => b"function FA$(H,A){if(H.questions.some((_)=>!wc.includes(_.kind)))return null;",
            12 => b"let T=H.findIndex((B)=>B.id===\"review\");if(!_||!I||T<0)return H;let v=[...H];",
            13 => b"function BJ(H){return H.type===\"sponsored-proposal\"}",
            14 => b"function MA$(H,A){if(!H.show||H.questions.length===0)return null;",
            15 => b"_1$=({width:H})=>{let A=YU((L)=>L.survey);if(!YU((L)=>L.eligible)||!A||A.status!==\"asking\")return null;return Z(tiL,{state:A,width:H})};",
            16 => b"b0H=({ad:H,width:A,variant:$=\"card\",onClick:L,onImpression:_})=>",
            17 => b"BeA=({ad:H,onClick:A,onImpression:$,arm:L=\"control\",expanded:_=!1,chordHint:f,panelRows:I=0,onToggle:D,onDockClick:E,onClose:M})=>",
            18 => b"$kA=(H)=>{let A=H?.enabled??!0,$=H?.forceStart??!1,L=H?.provider??\"gravity\",_=H?.surface,f=H?.inline??!1",
            19 => b"Z1H=({ad:H,width:A,selected:$,activateRef:L,reportClick:_=GDH,open:f=rf})=>",
            20 => b"function wMA(H){return dh$.concat(H.attribution?lh$:nh$,oh$)}",
            21 => b"async function awA(H,A){let $=/^workspace:([0-9a-f-]{36})$/i.exec(H)?.[1],L=$?null:vxH(H);if(!L&&!$)return{status:\"unavailable\"};",
            22 => b"async function eM$(H){if(cM$)return;cM$=!0;try{let A=await dM$().getState(),$=H??Date.now(),",
            23 => b"async function iRL(H){if(Qu)return;try{let A=rL();if(!A)return;let $=await tg(()=>fetch(`${XM}/api/v1/ads/engagement`",
            24 => b"function JsL(H,A){let $=rL();if(!$)return;fetch(`${XM}/api/v1/ads/click-return`",
            25 => b"c0$=({block:H,availableWidth:A,run:$=null})=>",
            26 => b"return async(_)=>{let f=$();if(!f)return;try{let I=await L(`${A}${",
            _ => unreachable!(),
        }
    }

    #[test]
    fn test_all_26_patches_have_unique_ids_and_valid_anchors() {
        assert_eq!(ALL_PATCHES.len(), 26);
        for (idx, patch) in ALL_PATCHES.iter().enumerate() {
            assert_eq!(patch.id, idx + 1);
            assert!(matches!(patch.orig.tokens[patch.orig.anchor_idx], Token::Lit(_)));
            assert!(matches!(patch.repl.tokens[patch.repl.anchor_idx], Token::Lit(_)));
        }
    }

    #[test]
    fn test_patching_synthetic_buffer() {
        let mut buf = Vec::new();
        for patch in &ALL_PATCHES {
            buf.extend_from_slice(b"var p=");
            buf.extend_from_slice(synthetic_0236_sample(patch.id));
            buf.extend_from_slice(b"\n");
        }

        let orig_len = buf.len();
        let scan_before = scan_binary(&buf);
        for res in &scan_before {
            assert_eq!(res.state, SignatureState::Unpatched, "Patch #{} unpatched check", res.patch.id);
        }

        let applied = apply_patches_in_memory(&mut buf).expect("apply must succeed");
        assert_eq!(applied, 26);
        assert_eq!(buf.len(), orig_len);

        let scan_after = scan_binary(&buf);
        for res in &scan_after {
            assert_eq!(res.state, SignatureState::AlreadyPatched, "Patch #{} already patched check", res.patch.id);
        }

        // Re-applying is idempotent
        let re_applied = apply_patches_in_memory(&mut buf).expect("idempotent apply");
        assert_eq!(re_applied, 0);
    }
}
